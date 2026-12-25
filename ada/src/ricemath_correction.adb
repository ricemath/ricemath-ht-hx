with Ricemath_Floats;
with Ricemath_Crossflow_Mixed;
with Ricemath_Crossflow_Inverse;
with Ricemath_Flow_Inverse;

package body Ricemath_Correction is
   package Math is new Ricemath_Floats (Real);
   package Mixed is new Ricemath_Crossflow_Mixed (Real, Types);
   package Unmixed is new Ricemath_Crossflow_Inverse (Real, Types);
   package Flow is new Ricemath_Flow_Inverse (Real, Types);
   use Math, Types, Ricemath_Ht_Hx, Mixed;
   function No (Reason : String) return Result
   is (Failure (No_Value_Error (Reason)));
   function Check_Inputs (P, R : Real; N : Natural := 1) return Result
   is (if not Is_Finite (P) or else P < 0.0 or else P > 1.0
       then Failure (Invalid ("p", "must be finite, at least 0 and at most 1"))
       elsif not Is_Finite (R) or else R < 0.0
       then Failure (Invalid ("r", "must be finite and at least 0"))
       elsif N = 0
       then Failure (Invalid ("shell_passes", "must be at least 1"))
       else Success (0.0));
   function Shell_Tube_Max_P (R : Real; Shell_Passes : Natural) return Result
   is
      Check       : constant Result := Check_Inputs (0.0, R, Shell_Passes);
      P1, N, W, D : Real;
   begin
      if not Check.Ok then
         return Check;
      elsif R = 0.0 then
         return Value (1.0);
      end if;
      P1 := 2.0 / (1.0 + R + Sqrt (1.0 + R * R));
      if Shell_Passes = 1 then
         return Value (P1);
      end if;
      N := Real (Long_Float (Shell_Passes));
      W := P1 / (1.0 - P1);
      D := 1.0 - R;
      return
        Value
          ((if D = 0.0
            then (N * W) / (N * W + 1.0)
            else 1.0 / (1.0 + D / Exp_M1 (N * Ln_1p (W * D)))));
   end Shell_Tube_Max_P;
   function Shell_Tube_Correction_Factor
     (P, R : Real; Shell_Passes : Natural) return Result
   is
      Check                        : constant Result :=
        Check_Inputs (P, R, Shell_Passes);
      Limit                        : Result;
      D, P1, S, Lo, Num, Den, N, H : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      D := 1.0 - R;
      if P = 0.0 or R = 0.0 then
         return Value (1.0);
      elsif P >= 1.0 or else P * R >= 1.0 then
         return No ("P is at or above 1, or P times R is at or above 1");
      end if;
      if Shell_Passes > 1 then
         Limit := Shell_Tube_Max_P (R, Shell_Passes);
         if not Limit.Ok then
            return Limit;
         elsif P >= Limit.Value then
            return
              No ("P is at or above the largest P of this R and shell count");
         end if;
      end if;
      N := Real (Long_Float (Shell_Passes));
      if Shell_Passes = 1 then
         P1 := P;
      elsif D = 0.0 then
         P1 := P / (N - (N - 1.0) * P);
      else
         H := Exp_M1 (Ln_1p (P * D / (1.0 - P)) / N);
         P1 := H / (H + D);
      end if;
      S := Sqrt (1.0 + R * R);
      Lo := 2.0 - P1 * (R + 1.0 + S);
      if Lo <= 0.0 then
         return No ("P is at or above the largest P of the 1-2 exchanger");
      end if;
      Num :=
        (if D = 0.0
         then P1 / (1.0 - P1)
         else Ln_1p (-(P1 * D) / (1.0 - P1 * R)) / (-D));
      Den := Ln_1p (2.0 * P1 * S / Lo);
      return Value (S * Num / Den);
   end Shell_Tube_Correction_Factor;
   function Correction_Factor (A : Arrangement; P, R : Real) return Result is
      Check  : constant Result := Check_Inputs (P, R);
      V, Cr  : Real;
      Nc, Na : Result;
   begin
      if not Check.Ok then
         return Check;
      end if;
      if A.Kind = Shell_Tube then
         return Shell_Tube_Correction_Factor (P, R, A.Shell_Passes);
      elsif A.Kind = Crossflow_Both_Mixed then
         return
           Failure
             (Invalid
                ("arrangement",
                 "no correction factor for crossflow with both fluids mixed"));
      elsif A.Kind = Counterflow or else P = 0.0 then
         return Value (1.0);
      end if;
      V := (if R <= 1.0 then P else P * R);
      Cr := (if R <= 1.0 then R else 1.0 / R);
      if V >= 1.0 then
         return No ("P times R is at or above 1");
      end if;
      Nc := Flow.Counterflow_Ntu (V, Cr);
      if not Nc.Ok then
         return Nc;
      end if;
      Na :=
        (case A.Kind is
           when Parallel_Flow        => Flow.Parallel_Flow_Ntu (V, Cr),
           when Crossflow_Unmixed    => Unmixed.Crossflow_Unmixed_Ntu (V, Cr),
           when Crossflow_Cmax_Mixed => Mixed.Crossflow_Cmax_Mixed_Ntu (V, Cr),
           when others               =>
             Mixed.Crossflow_Cmin_Mixed_Ntu (V, Cr));
      return (if not Na.Ok then Na else Value (Nc.Value / Na.Value));
   end Correction_Factor;
   function Crossflow_Both_Mixed_Correction_Factor (P, R : Real) return Result
   is
      Check : constant Result := Check_Inputs (P, R);
      V, Cr : Real;
      C, B  : Result;
   begin
      if not Is_Finite (P) or else P < 0.0 or else P > 1.0 then
         return Failure (Invalid ("p", "must be finite and in [0, 1]"));
      elsif not Check.Ok then
         return Check;
      elsif P = 0.0 then
         return Value (1.0);
      end if;
      if R <= 1.0 then
         V := P;
         Cr := R;
      else
         V := P * R;
         Cr := 1.0 / R;
      end if;
      if V >= 1.0 then
         return No ("P times R is at or above 1");
      end if;
      C := Flow.Counterflow_Ntu (V, Cr);
      if not C.Ok then
         return C;
      end if;
      B := Mixed.Crossflow_Both_Mixed_Ntu (V, Cr);
      if not B.Ok then
         return B;
      end if;
      return Value (C.Value / B.Value);
   end Crossflow_Both_Mixed_Correction_Factor;
end Ricemath_Correction;
