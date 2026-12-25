package body Ricemath_Measured_Diff is

   function Name (Names : String; I : Positive) return String is
      First : Positive := Names'First;
      Count : Positive := 1;
   begin
      for K in Names'Range loop
         if Names (K) = ',' then
            if Count = I then
               return Names (First .. K - 1);
            end if;
            Count := Count + 1;
            First := K + 1;
         end if;
      end loop;
      return Names (First .. Names'Last);
   end Name;

   function Propagate
     (F      : access function (X : Gradient) return Types.Result;
      X, U   : Gradient;
      Lo, Hi : Gradient;
      N      : Positive;
      Names  : String;
      Corr   : Correlation) return Measured_Result
   is
      B    : constant Types.Result := F (X);
      Bad  : constant Natural := Bad_Std_Dev (U, N);
      Note : String (1 .. 96) := [others => ' '];
      Last : Natural := 0;
      G    : Gradient := [others => 0.0];

      function At_Point (I : Positive; V : Real) return Real is
         Y : Gradient := X;
      begin
         Y (I) := V;
         declare
            R : constant Types.Result := F (Y);
         begin
            return (if R.Ok then R.Value else Real'Last);
         end;
      end At_Point;

      function Derivative (I : Positive) return Real is
         V  : constant Real := X (I);
         H  : constant Real :=
           1.0E-5 * (if abs V > 1.0E-3 then abs V else 1.0E-3);
         H2 : constant Real := H / 2.0;
      begin
         if V - H < Lo (I) then
            return
              (-3.0 * At_Point (I, V) + 4.0 * At_Point (I, V + H)
               - At_Point (I, V + 2.0 * H)) / (2.0 * H);
         elsif V + H > Hi (I) then
            return
              (3.0 * At_Point (I, V) - 4.0 * At_Point (I, V - H)
               + At_Point (I, V - 2.0 * H)) / (2.0 * H);
         end if;
         declare
            D1 : constant Real :=
              (At_Point (I, V + H) - At_Point (I, V - H)) / (2.0 * H);
            D2 : constant Real :=
              (At_Point (I, V + H2) - At_Point (I, V - H2)) / H;
         begin
            return (4.0 * D2 - D1) / 3.0;
         end;
      end Derivative;
   begin
      if not B.Ok then
         return (Ok => False, Failure => B.Failure);
      end if;
      if Bad /= 0 then
         return
           (Ok      => False,
            Failure =>
              Ricemath_Ht_Hx.Invalid
                ("std_dev",
                 "std_dev of " & Name (Names, Bad)
                 & " must be finite, at least 0"));
      end if;
      if Corr'Length (1) /= N or else Corr'Length (2) /= N then
         return
           (Ok      => False,
            Failure =>
              Ricemath_Ht_Hx.Invalid
                ("correlation", "must have one row and column per input"));
      end if;
      for I in 1 .. N loop
         G (I) := Derivative (I);
         if U (I) > 0.0
           and then (X (I) - 2.0 * U (I) < Lo (I)
                     or else X (I) + 2.0 * U (I) > Hi (I))
         then
            declare
               Text : constant String :=
                 "near_limit: " & Name (Names, I)
                 & " +/- 2 std_dev leaves its range";
               Join : constant String :=
                 (if Last = 0 then Text else Note (1 .. Last) & "; " & Text);
            begin
               Last := Natural'Min (Join'Length, Note'Last);
               Note (1 .. Last) := Join (Join'First .. Join'First + Last - 1);
            end;
         end if;
      end loop;
      return
        Make
          (B.Value,
           Combined (G, U, N, Corr),
           G,
           (if Last = 0 then None else Near_Limit),
           Note (1 .. Last));
   end Propagate;
end Ricemath_Measured_Diff;
