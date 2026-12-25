with Ricemath_Floats;

package body Ricemath_Measured_Diff is
   package Math is new Ricemath_Floats (Real);
   use Math;

   function Lift (R : Types.Result) return Outs
   is (if R.Ok
       then (Ok => True, V => [R.Value, others => 0.0])
       else (Ok => False, Failure => R.Failure));

   function Propagate (X, U : Vec; Corr : Correlation) return Measured_Results
   is
      type Kind is (Central, Forward, Backward);
      type Offsets is array (1 .. 5) of Integer;
      type Weights is array (1 .. 5) of Real;

      Off  : constant array (Kind) of Offsets :=
        [Central  => [-2, -1, 1, 2, 0],
         Forward  => [0, 1, 2, 3, 4],
         Backward => [0, -1, -2, -3, -4]];
      Wt   : constant array (Kind) of Weights :=
        [Central  => [1.0 / 12.0, -8.0 / 12.0, 8.0 / 12.0, -1.0 / 12.0, 0.0],
         Forward  => [-25.0 / 12.0, 4.0, -3.0, 4.0 / 3.0, -0.25],
         Backward => [25.0 / 12.0, -4.0, 3.0, -4.0 / 3.0, 0.25]];
      Used : constant array (Kind) of Positive := [4, 5, 5];

      Base : constant Outs := F (X);
      Bad  : constant Natural := Bad_Std_Dev (U, N);

      function Name_Of (I : Positive) return String;
      function Fail (E : Ricemath_Ht_Hx.Error) return Measured_Results;

      function Name_Of (I : Positive) return String is
         First : Positive := Names'First;
         Count : Positive := 1;
      begin
         for J in Names'Range loop
            if Names (J) = ',' then
               if Count = I then
                  return Names (First .. J - 1);
               end if;
               Count := Count + 1;
               First := J + 1;
            end if;
         end loop;
         return Names (First .. Names'Last);
      end Name_Of;

      function Fail (E : Ricemath_Ht_Hx.Error) return Measured_Results is
         R : constant Measured_Results (1 .. M) :=
           [others => (Ok => False, Failure => E)];
      begin
         return R;
      end Fail;

      Grad         : array (1 .. M) of Gradient := [others => [others => 0.0]];
      Note         : String (1 .. Ricemath_Ht_Hx.Max_Text) := [others => ' '];
      Last         : Natural := 0;
      Kind_Of_Note : Note_Kind := None;

      procedure Add (Text : String);
      procedure Derive (I : Positive; Done : out Boolean);

      procedure Add (Text : String) is
         Joined : constant String :=
           (if Last = 0 then Text else Note (1 .. Last) & "; " & Text);
      begin
         Last := Natural'Min (Joined'Length, Note'Last);
         Note (1 .. Last) := Joined (Joined'First .. Joined'First + Last - 1);
         Kind_Of_Note := Near_Limit;
      end Add;

      --  The derivative of each output with respect to input I; False when no stencil fits.
      procedure Derive (I : Positive; Done : out Boolean) is
         H0 : constant Real :=
           (if Kinds (Kinds'First + I - 1) = 'x'
            then 1.0E-3
            else 1.0E-3 * Maximum (abs X (I), 1.0E-3));
         H  : constant Real := (X (I) + H0) - X (I);
      begin
         Done := False;
         for K in Kind loop
            declare
               Sum : array (1 .. M) of Real := [others => 0.0];
               Fit : Boolean := True;
            begin
               for S in 1 .. Used (K) loop
                  declare
                     P : Vec := X;
                  begin
                     P (I) := X (I) + Real (Off (K) (S)) * H;
                     if Off (K) (S) = 0 then
                        for Q in 1 .. M loop
                           Sum (Q) := Sum (Q) + Wt (K) (S) * Base.V (Q);
                        end loop;
                     else
                        declare
                           E : constant Outs := F (P);
                        begin
                           if not E.Ok then
                              Fit := False;
                           else
                              for Q in 1 .. M loop
                                 if not Is_Finite (E.V (Q)) then
                                    Fit := False;
                                 else
                                    Sum (Q) := Sum (Q) + Wt (K) (S) * E.V (Q);
                                 end if;
                              end loop;
                           end if;
                        end;
                     end if;
                  end;
                  exit when not Fit;
               end loop;
               if Fit then
                  for Q in 1 .. M loop
                     Grad (Q) (I) := Sum (Q) / H;
                  end loop;
                  Done := True;
                  return;
               end if;
            end;
         end loop;
      end Derive;
   begin
      if not Base.Ok then
         return Fail (Base.Failure);
      end if;
      if Bad /= 0 then
         return
           Fail
             (Ricemath_Ht_Hx.Invalid
                ("std_dev",
                 "std_dev of "
                 & Name_Of (Bad)
                 & " must be finite, at least 0"));
      end if;
      if Corr'Length (1) /= N or else Corr'Length (2) /= N then
         return
           Fail
             (Ricemath_Ht_Hx.Invalid
                ("correlation", "must have one row and column per input"));
      end if;
      for I in 1 .. N loop
         declare
            Done : Boolean;
            Lo   : constant Real := X (I) - 2.0 * U (I);
            Hi   : constant Real := X (I) + 2.0 * U (I);
            K    : constant Character := Kinds (Kinds'First + I - 1);
         begin
            Derive (I, Done);
            if not Done and then U (I) > 0.0 then
               Add ("near_limit: derivative of " & Name_Of (I) & " not found");
            end if;
            if (K /= 'x' and then Lo < 0.0) or else (K = 'u' and then Hi > 1.0)
            then
               Add
                 ("near_limit: "
                  & Name_Of (I)
                  & " +/- 2 std_dev leaves its range");
            end if;
         end;
      end loop;
      declare
         R : Measured_Results (1 .. M) :=
           [others => Unavailable ("not computed")];
      begin
         for Q in 1 .. M loop
            R (Q) :=
              Make
                (Base.V (Q),
                 Combined (Grad (Q), U, N, Corr),
                 Grad (Q),
                 Kind_Of_Note,
                 Note (1 .. Last));
         end loop;
         return R;
      end;
   end Propagate;
end Ricemath_Measured_Diff;
