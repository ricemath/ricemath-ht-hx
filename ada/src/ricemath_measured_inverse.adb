with Ricemath_Floats;

package body Ricemath_Measured_Inverse is
   package Math is new Ricemath_Floats (Real);
   use Math;

   function Name (I : Positive) return String
   is (if I = 1 then "effectiveness" else "cr");

   --  Checks, near_limit note and propagation shared by the two functions.
   function Finish
     (B : Types.Result; X, U, G : Gradient; Corr : Correlation)
      return Measured_Result
   is
      Bad  : constant Natural := Bad_Std_Dev (U, 2);
      Note : String (1 .. 96) := [others => ' '];
      Last : Natural := 0;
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
                 "std_dev of " & Name (Bad) & " must be finite, at least 0"));
      end if;
      if Corr'Length (1) /= 2 or else Corr'Length (2) /= 2 then
         return
           (Ok      => False,
            Failure =>
              Ricemath_Ht_Hx.Invalid
                ("correlation", "must have one row and column per input"));
      end if;
      for I in 1 .. 2 loop
         if X (I) - 2.0 * U (I) < 0.0 or else X (I) + 2.0 * U (I) > 1.0 then
            declare
               Text : constant String :=
                 "near_limit: " & Name (I) & " +/- 2 std_dev leaves its range";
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
           Combined (G, U, 2, Corr),
           G,
           (if Last = 0 then None else Near_Limit),
           Note (1 .. Last));
   end Finish;

   --  ntu = ln ((1 - cr e) / (1 - e)) / (1 - cr).
   function Counter_Gradient (E, Cr : Real) return Gradient is
      D : constant Real := 1.0 - Cr;
      W : constant Real := E / (1.0 - E);
      G : constant Real := 1.0 / ((1.0 - E) * (1.0 - Cr * E));
   begin
      if abs D < 1.0E-5 then
         --  Series of ln (1 + w d) / d about d = 0.
         return
           [G, W * W / 2.0 - 2.0 * W * W * W * D / 3.0, 0.0, 0.0, 0.0, 0.0];
      end if;
      return
        [G,
         (-E / ((1.0 - Cr * E) * D))
         + Ln ((1.0 - Cr * E) / (1.0 - E)) / (D * D),
         0.0,
         0.0,
         0.0,
         0.0];
   end Counter_Gradient;

   --  ntu = -ln (1 - e (1 + cr)) / (1 + cr).
   function Parallel_Gradient (E, Cr : Real; Ntu : Real) return Gradient is
      S : constant Real := 1.0 + Cr;
      A : constant Real := 1.0 - E * S;
   begin
      return [1.0 / A, E / (A * S) - Ntu / S, 0.0, 0.0, 0.0, 0.0];
   end Parallel_Gradient;

   function Counterflow_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      B : constant Types.Result :=
        Plain.Counterflow_Ntu (Effectiveness.Value, Cr.Value);
   begin
      return
        Finish
          (B,
           [Effectiveness.Value, Cr.Value, 0.0, 0.0, 0.0, 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, 0.0, 0.0, 0.0, 0.0],
           (if B.Ok
            then Counter_Gradient (Effectiveness.Value, Cr.Value)
            else [others => 0.0]),
           Corr);
   end Counterflow_Ntu;

   function Counterflow_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result
   is (Counterflow_Ntu (Effectiveness, Cr, Identity (2)));

   function Parallel_Flow_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      B : constant Types.Result :=
        Plain.Parallel_Flow_Ntu (Effectiveness.Value, Cr.Value);
   begin
      return
        Finish
          (B,
           [Effectiveness.Value, Cr.Value, 0.0, 0.0, 0.0, 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, 0.0, 0.0, 0.0, 0.0],
           (if B.Ok
            then Parallel_Gradient (Effectiveness.Value, Cr.Value, B.Value)
            else [others => 0.0]),
           Corr);
   end Parallel_Flow_Ntu;

   function Parallel_Flow_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result
   is (Parallel_Flow_Ntu (Effectiveness, Cr, Identity (2)));

   function Phase_Change_Ntu (Effectiveness : Measured) return Measured_Result
   is
      B : constant Types.Result :=
        Plain.Phase_Change_Ntu (Effectiveness.Value);
   begin
      return
        Finish
          (B,
           [Effectiveness.Value, 0.0, 0.0, 0.0, 0.0, 0.0],
           [Effectiveness.Std_Dev, 0.0, 0.0, 0.0, 0.0, 0.0],
           (if B.Ok
            then [1.0 / (1.0 - Effectiveness.Value), 0.0, 0.0, 0.0, 0.0, 0.0]
            else [others => 0.0]),
           Identity (2));
   end Phase_Change_Ntu;
end Ricemath_Measured_Inverse;
