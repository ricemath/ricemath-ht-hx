with Ricemath_Floats;

package body Ricemath_Measured_Flow is
   package Math is new Ricemath_Floats (Real);
   use Math;

   function Input_Name (I : Positive) return String
   is (if I = 1 then "ntu" else "cr");

   --  Value and the full gradient of the exponential formula (ntu, cr) of the counterflow
   --  relation; at cr = 1 the limit of the gradient.
   function Counter_Gradient (Ntu, Cr : Real) return Gradient is
      D : constant Real := 1.0 - Cr;
      S : constant Real := (1.0 + Ntu) * (1.0 + Ntu);
   begin
      if D = 0.0 then
         return [1.0 / S, -(Ntu * Ntu) / (2.0 * S), 0.0, 0.0, 0.0, 0.0];
      end if;
      declare
         E : constant Real := Exp (-(Ntu * D));
         Q : constant Real := (1.0 - Cr * E) * (1.0 - Cr * E);
      begin
         return
           [D * D * E / Q,
            E * ((1.0 - E) * (1.0 + Cr * Ntu) - Ntu * (1.0 - Cr * E)) / Q,
            0.0,
            0.0,
            0.0,
            0.0];
      end;
   end Counter_Gradient;

   function Parallel_Gradient (Ntu, Cr : Real) return Gradient is
      S : constant Real := 1.0 + Cr;
      E : constant Real := Exp (-(Ntu * S));
   begin
      return [E, Ntu * E / S - (1.0 - E) / (S * S), 0.0, 0.0, 0.0, 0.0];
   end Parallel_Gradient;

   function Join (A, B : String) return String
   is (if A = "" then B elsif B = "" then A else A & "; " & B);

   --  The checks and the propagation shared by the three functions.
   function Build
     (F    : Fn;
      Base : Types.Result;
      X    : Gradient;
      U    : Gradient;
      N    : Positive;
      G    : Gradient;
      Corr : Correlation) return Measured_Result
   is
      Bad  : constant Natural := Bad_Std_Dev (U, N);
      Note : String (1 .. 96) := [others => ' '];
      Last : Natural := 0;
      Kind : Note_Kind := None;
      Grad : Gradient := G;
      Sd   : Real;

      procedure Add (Text : String);

      procedure Add (Text : String) is
         Joined : constant String := Join (Note (1 .. Last), Text);
      begin
         Last := Natural'Min (Joined'Length, Note'Last);
         Note (1 .. Last) := Joined (Joined'First .. Joined'First + Last - 1);
         Kind := Near_Limit;
      end Add;
   begin
      if not Base.Ok then
         return (Ok => False, Failure => Base.Failure);
      end if;
      if Bad /= 0 then
         return
           (Ok      => False,
            Failure =>
              Ricemath_Ht_Hx.Invalid
                ("std_dev",
                 "std_dev of "
                 & Input_Name (Bad)
                 & " must be finite, at least 0"));
      end if;
      if Corr'Length (1) /= N or else Corr'Length (2) /= N then
         return
           (Ok      => False,
            Failure =>
              Ricemath_Ht_Hx.Invalid
                ("correlation", "must have one row and column per input"));
      end if;
      --  WARNING near_limit: nominal +/- 2 std_dev leaves the range of an input.
      for I in 1 .. N loop
         declare
            Lo : constant Real := X (I) - 2.0 * U (I);
            Hi : constant Real := X (I) + 2.0 * U (I);
         begin
            if Lo < 0.0 or else (I = 2 and then Hi > 1.0) then
               Add
                 ("near_limit: "
                  & Input_Name (I)
                  & " +/- 2 std_dev leaves its range");
            end if;
         end;
      end loop;
      Sd := Combined (G, U, N, Corr);
      --  SEAM at cr = 1 of the counterflow relation: a corner when the step is small.
      if F = Counterflow
        and then U (2) > 0.0
        and then abs (1.0 - X (2)) <= 2.0 * U (2)
      then
         declare
            Side_B : constant Gradient :=
              [1.0 / ((1.0 + X (1)) * (1.0 + X (1))), 0.0, 0.0, 0.0, 0.0, 0.0];
            Ub     : constant Real := Combined (Side_B, U, N, Corr);
            Ua     : constant Real := Sd;
            Big    : constant Real := Maximum (Ua, Ub);
            Left   : constant Types.Result :=
              Plain.Counterflow_Effectiveness (X (1), 1.0 - Epsilon);
            Step   : constant Real := abs (Left.Value - X (1) / (1.0 + X (1)));
         begin
            if Big > 0.0 then
               if Step > 0.01 * Big then
                  return
                    (Ok      => False,
                     Failure =>
                       Ricemath_Ht_Hx.No_Value_Error
                         ("jump at cr = 1: step above 0.01 std_dev"));
               end if;
               if Ub > Ua then
                  Grad := Side_B;
               end if;
               Grad :=
                 [for I in Grad'Range => Grad (I) * ((Big + Step) / Big)];
               Sd := Big + Step;
               Add ("near_limit: corner at cr = 1");
            end if;
         end;
      end if;
      return Make (Base.Value, Sd, Grad, Kind, Note (1 .. Last));
   end Build;

   function Counterflow_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      B : constant Types.Result :=
        Plain.Counterflow_Effectiveness (Ntu.Value, Cr.Value);
   begin
      return
        Build
          (Counterflow,
           B,
           [Ntu.Value, Cr.Value, 0.0, 0.0, 0.0, 0.0],
           [Ntu.Std_Dev, Cr.Std_Dev, 0.0, 0.0, 0.0, 0.0],
           2,
           (if B.Ok
            then Counter_Gradient (Ntu.Value, Cr.Value)
            else [others => 0.0]),
           Corr);
   end Counterflow_Effectiveness;

   function Counterflow_Effectiveness
     (Ntu, Cr : Measured) return Measured_Result
   is (Counterflow_Effectiveness (Ntu, Cr, Identity (2)));

   function Parallel_Flow_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      B : constant Types.Result :=
        Plain.Parallel_Flow_Effectiveness (Ntu.Value, Cr.Value);
   begin
      return
        Build
          (Parallel_Flow,
           B,
           [Ntu.Value, Cr.Value, 0.0, 0.0, 0.0, 0.0],
           [Ntu.Std_Dev, Cr.Std_Dev, 0.0, 0.0, 0.0, 0.0],
           2,
           (if B.Ok
            then Parallel_Gradient (Ntu.Value, Cr.Value)
            else [others => 0.0]),
           Corr);
   end Parallel_Flow_Effectiveness;

   function Parallel_Flow_Effectiveness
     (Ntu, Cr : Measured) return Measured_Result
   is (Parallel_Flow_Effectiveness (Ntu, Cr, Identity (2)));

   function Phase_Change_Effectiveness (Ntu : Measured) return Measured_Result
   is
      B : constant Types.Result :=
        Plain.Phase_Change_Effectiveness (Ntu.Value);
   begin
      return
        Build
          (Phase_Change,
           B,
           [Ntu.Value, 0.0, 0.0, 0.0, 0.0, 0.0],
           [Ntu.Std_Dev, 0.0, 0.0, 0.0, 0.0, 0.0],
           1,
           (if B.Ok
            then [Exp (-Ntu.Value), 0.0, 0.0, 0.0, 0.0, 0.0]
            else [others => 0.0]),
           Identity (1));
   end Phase_Change_Effectiveness;
end Ricemath_Measured_Flow;
