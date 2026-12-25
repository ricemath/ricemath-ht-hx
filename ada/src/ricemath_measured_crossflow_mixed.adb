with Ricemath_Floats;

package body Ricemath_Measured_Crossflow_Mixed is
   package Math is new Ricemath_Floats (Real);
   use Math;

   Series_Limit : constant Real := 1.0E-4;

   function Slope_Series (X, C : Real) return Real
   is (X * X / 2.0 + 2.0 * C * X * X * X / 3.0
       + 3.0 * C * C * X * X * X * X / 4.0);

   function Finish
     (B      : Types.Result;
      First  : Measured;
      Cr     : Measured;
      Is_Ntu : Boolean;
      G      : Gradient;
      Corr   : Correlation) return Measured_Result
   is
      U     : constant Gradient := [First.Std_Dev, Cr.Std_Dev, 0.0, 0.0];
      X     : constant Gradient := [First.Value, Cr.Value, 0.0, 0.0];
      Hi    : constant Gradient :=
        [(if Is_Ntu then Real'Last else 1.0), 1.0, 0.0, 0.0];
      Bad   : constant Natural := Bad_Std_Dev (U, 2);
      Grad  : Gradient := G;
      Note  : String (1 .. 96) := [others => ' '];
      Last  : Natural := 0;

      function Name (I : Positive) return String
      is (if I = 2 then "cr" elsif Is_Ntu then "ntu" else "effectiveness");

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
         if not Is_Finite (Grad (I)) then
            if U (I) > 0.0 then
               return Unavailable (Name (I));
            end if;
            Grad (I) := 0.0;
         end if;
      end loop;
      for I in 1 .. 2 loop
         if U (I) > 0.0
           and then (X (I) - 2.0 * U (I) < 0.0 or else X (I) + 2.0 * U (I) > Hi (I))
         then
            Add ("near_limit: " & Name (I) & " +/- 2 std_dev leaves its range");
         end if;
      end loop;
      return
        Make
          (B.Value,
           Combined (Grad, U, 2, Corr),
           Grad,
           (if Last = 0 then None else Near_Limit),
           Note (1 .. Last));
   end Finish;

   --  E = (1 - exp (-c a)) / c with a = 1 - exp (-n).
   function Cmax_Gradient (N, C : Real) return Gradient is
      A : constant Real := -Exp_M1 (-N);
      W : constant Real := Exp (-(C * A));
   begin
      if C * A < Series_Limit then
         return
           [W * Exp (-N),
            -(A * A / 2.0) + C * A * A * A / 3.0
            - C * C * A * A * A * A / 8.0,
            0.0, 0.0];
      end if;
      return [W * Exp (-N), A * W / C - (1.0 - W) / (C * C), 0.0, 0.0];
   end Cmax_Gradient;

   --  E = 1 - exp (-g) with g = (1 - exp (-c n)) / c.
   function Cmin_Gradient (N, C : Real) return Gradient is
      Q : constant Real := Exp (-(C * N));
   begin
      if C * N < Series_Limit then
         declare
            Gg : constant Real :=
              N - C * N * N / 2.0 + C * C * N * N * N / 6.0;
            W  : constant Real := Exp (-Gg);
         begin
            return
              [W * Q,
               W * (-(N * N / 2.0) + C * N * N * N / 3.0
                    - C * C * N * N * N * N / 8.0),
               0.0, 0.0];
         end;
      end if;
      declare
         Gg : constant Real := -Exp_M1 (-(C * N)) / C;
         W  : constant Real := Exp (-Gg);
      begin
         return [W * Q, W * (N * Q / C - Gg / C), 0.0, 0.0];
      end;
   end Cmin_Gradient;

   --  ntu = -ln (1 - a), a = -ln (1 - c e) / c.
   function Cmax_Ntu_Gradient (E, C : Real; Ntu : Real) return Gradient is
      A  : constant Real := 1.0 - Exp (-Ntu);
      D  : constant Real := 1.0 - C * E;
      Da : constant Real :=
        (if C * E < Series_Limit
         then Slope_Series (E, C)
         else E / (D * C) + Ln_1p (-(C * E)) / (C * C));
   begin
      return [1.0 / ((1.0 - A) * D), Da / (1.0 - A), 0.0, 0.0];
   end Cmax_Ntu_Gradient;

   --  ntu = -ln (1 - b) / c, b = -c ln (1 - e).
   function Cmin_Ntu_Gradient (E, C : Real; Ntu : Real) return Gradient is
      M : constant Real := -Ln_1p (-E);
      B : constant Real := C * M;
   begin
      if B < Series_Limit then
         return [1.0 / ((1.0 - B) * (1.0 - E)), Slope_Series (M, C), 0.0, 0.0];
      end if;
      return
        [1.0 / ((1.0 - B) * (1.0 - E)),
         M / ((1.0 - B) * C) - Ntu / C,
         0.0, 0.0];
   end Cmin_Ntu_Gradient;

   function Crossflow_Cmax_Mixed_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      B : constant Types.Result :=
        Plain.Crossflow_Cmax_Mixed_Effectiveness (Ntu.Value, Cr.Value);
   begin
      return
        Finish
          (B, Ntu, Cr, True,
           (if B.Ok then Cmax_Gradient (Ntu.Value, Cr.Value) else [others => 0.0]),
           Corr);
   end Crossflow_Cmax_Mixed_Effectiveness;

   function Crossflow_Cmax_Mixed_Effectiveness
     (Ntu, Cr : Measured) return Measured_Result
   is (Crossflow_Cmax_Mixed_Effectiveness (Ntu, Cr, Identity (2)));

   function Crossflow_Cmin_Mixed_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      B : constant Types.Result :=
        Plain.Crossflow_Cmin_Mixed_Effectiveness (Ntu.Value, Cr.Value);
   begin
      return
        Finish
          (B, Ntu, Cr, True,
           (if B.Ok then Cmin_Gradient (Ntu.Value, Cr.Value) else [others => 0.0]),
           Corr);
   end Crossflow_Cmin_Mixed_Effectiveness;

   function Crossflow_Cmin_Mixed_Effectiveness
     (Ntu, Cr : Measured) return Measured_Result
   is (Crossflow_Cmin_Mixed_Effectiveness (Ntu, Cr, Identity (2)));

   function Crossflow_Cmax_Mixed_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      B : constant Types.Result :=
        Plain.Crossflow_Cmax_Mixed_Ntu (Effectiveness.Value, Cr.Value);
   begin
      return
        Finish
          (B, Effectiveness, Cr, False,
           (if B.Ok
            then Cmax_Ntu_Gradient (Effectiveness.Value, Cr.Value, B.Value)
            else [others => 0.0]),
           Corr);
   end Crossflow_Cmax_Mixed_Ntu;

   function Crossflow_Cmax_Mixed_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result
   is (Crossflow_Cmax_Mixed_Ntu (Effectiveness, Cr, Identity (2)));

   function Crossflow_Cmin_Mixed_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      B : constant Types.Result :=
        Plain.Crossflow_Cmin_Mixed_Ntu (Effectiveness.Value, Cr.Value);
   begin
      return
        Finish
          (B, Effectiveness, Cr, False,
           (if B.Ok
            then Cmin_Ntu_Gradient (Effectiveness.Value, Cr.Value, B.Value)
            else [others => 0.0]),
           Corr);
   end Crossflow_Cmin_Mixed_Ntu;

   function Crossflow_Cmin_Mixed_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result
   is (Crossflow_Cmin_Mixed_Ntu (Effectiveness, Cr, Identity (2)));
end Ricemath_Measured_Crossflow_Mixed;
