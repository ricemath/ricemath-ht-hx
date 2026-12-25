with Ricemath_Floats;

package body Ricemath_Measured_Crossflow_Unmixed is
   package Math is new Ricemath_Floats (Real);
   use Math;

   --  Partial derivatives of 1 - exp (a (exp (-c p) - 1) / c) with a = n**0.22, p = n**0.78.
   function Approx_Gradient (N, C : Real) return Gradient is
      A : constant Real := Exp (0.22 * Ln (N));
      P : constant Real := Exp (0.78 * Ln (N));
   begin
      if C = 0.0 then
         declare
            W : constant Real := Exp (-N);
         begin
            return [W, -W * A * P * P / 2.0, 0.0, 0.0];
         end;
      end if;
      declare
         B  : constant Real := Exp_M1 (-(C * P));
         Eb : constant Real := Exp (-(C * P));
         W  : constant Real := Exp (A * B / C);
         Dn : constant Real :=
           (0.22 * A / N * B + A * Eb * (-C * 0.78 * P / N)) / C;
         Dc : constant Real := A * (-P * Eb * C - B) / (C * C);
      begin
         return [-W * Dn, -W * Dc, 0.0, 0.0];
      end;
   end Approx_Gradient;

   function Crossflow_Unmixed_Effectiveness_Approx
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      B    : constant Types.Result :=
        Plain.Crossflow_Unmixed_Effectiveness_Approx (Ntu.Value, Cr.Value);
      U    : constant Gradient := [Ntu.Std_Dev, Cr.Std_Dev, 0.0, 0.0];
      Bad  : constant Natural := Bad_Std_Dev (U, 2);
      Note : String (1 .. 96) := [others => ' '];
      Last : Natural := 0;

      procedure Add (Text : String);

      procedure Add (Text : String) is
         Join : constant String :=
           (if Last = 0 then Text else Note (1 .. Last) & "; " & Text);
      begin
         Last := Natural'Min (Join'Length, Note'Last);
         Note (1 .. Last) := Join (Join'First .. Join'First + Last - 1);
      end Add;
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
                 "std_dev of "
                 & (if Bad = 1 then "ntu" else "cr")
                 & " must be finite, at least 0"));
      end if;
      if Corr'Length (1) /= 2 or else Corr'Length (2) /= 2 then
         return
           (Ok      => False,
            Failure =>
              Ricemath_Ht_Hx.Invalid
                ("correlation", "must have one row and column per input"));
      end if;
      if Ntu.Value = 0.0 then
         if Ntu.Std_Dev > 0.0 then
            return Unavailable ("ntu");
         end if;
         return Make (B.Value, 0.0, [0.0, 0.0, 0.0, 0.0]);
      end if;
      declare
         G : constant Gradient := Approx_Gradient (Ntu.Value, Cr.Value);
      begin
         if Ntu.Std_Dev > 0.0 and then Ntu.Value - 2.0 * Ntu.Std_Dev < 0.0 then
            Add ("near_limit: ntu +/- 2 std_dev leaves its range");
         end if;
         if Cr.Std_Dev > 0.0
           and then (Cr.Value - 2.0 * Cr.Std_Dev < 0.0
                     or else Cr.Value + 2.0 * Cr.Std_Dev > 1.0)
         then
            Add ("near_limit: cr +/- 2 std_dev leaves its range");
         end if;
         return
           Make
             (B.Value,
              Combined (G, U, 2, Corr),
              G,
              (if Last = 0 then None else Near_Limit),
              Note (1 .. Last));
      end;
   end Crossflow_Unmixed_Effectiveness_Approx;

   function Crossflow_Unmixed_Effectiveness_Approx
     (Ntu, Cr : Measured) return Measured_Result
   is (Crossflow_Unmixed_Effectiveness_Approx (Ntu, Cr, Identity (2)));
end Ricemath_Measured_Crossflow_Unmixed;
