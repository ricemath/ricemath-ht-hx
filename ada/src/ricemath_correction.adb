with Ricemath_Floats;
with Ricemath_Crossflow_Mixed;
with Ricemath_Crossflow_Inverse;
with Ricemath_Flow_Inverse;

package body Ricemath_Correction is
   package Math is new Ricemath_Floats (Real);
   package Mixed is new Ricemath_Crossflow_Mixed (Real, Types);
   package Unmixed is new Ricemath_Crossflow_Inverse (Real, Types);
   package Flow is new Ricemath_Flow_Inverse (Real, Types);
   use Math;
   use Types;
   use Ricemath_Ht_Hx;
   function Inputs (P, R : Real; N : Natural := 1) return Result;
   function Inputs (P, R : Real; N : Natural := 1) return Result;
   function Inputs (P, R : Real; N : Natural := 1) return Result;
   function Inputs (P, R : Real; N : Natural := 1) return Result is
   begin
      if not Is_Finite (P) or else P < 0.0 or else P > 1.0 then
         return
           Failure (Invalid ("p", "must be finite, at least 0 and at most 1"));
      elsif not Is_Finite (R) or else R < 0.0 then
         return Failure (Invalid ("r", "must be finite and at least 0"));
      elsif N = 0 then
         return Failure (Invalid ("shell_passes", "must be at least 1"));
      end if;
      return Success (0.0);
   end Inputs;
   function P_Of_One_Shell (P, R : Real; Shell_Passes : Natural) return Real;
   function P_Of_One_Shell (P, R : Real; Shell_Passes : Natural) return Real;
   function P_Of_One_Shell (P, R : Real; Shell_Passes : Natural) return Real;
   function P_Of_One_Shell (P, R : Real; Shell_Passes : Natural) return Real is
      N : constant Real := Real (Long_Float (Shell_Passes));
      D : constant Real := 1.0 - R;
      H : Real;
   begin
      if Shell_Passes = 1 then
         return P;
      elsif D = 0.0 then
         return P / (N - (N - 1.0) * P);
      end if;
      H := Exp_M1 (Ln_1p (P * D / (1.0 - P)) / N);
      return H / (H + D);
   end P_Of_One_Shell;
   function Shell_Tube_Max_P (R : Real; Shell_Passes : Natural) return Result
   is
      Check             : constant Result := Inputs (0.0, R, Shell_Passes);
      S, P1, N, W, D, G : Real;
   begin
      if not Check.Ok then
         return Check;
      elsif R = 0.0 then
         return Mixed.Value (1.0);
      end if;
      S := Sqrt (1.0 + R * R);
      P1 := 2.0 / (1.0 + R + S);
      if Shell_Passes = 1 then
         return Mixed.Value (P1);
      end if;
      N := Real (Long_Float (Shell_Passes));
      W := P1 / (1.0 - P1);
      D := 1.0 - R;
      if D = 0.0 then
         return Mixed.Value ((N * W) / (N * W + 1.0));
      end if;
      G := Exp_M1 (N * Ln_1p (W * D));
      return Mixed.Value (1.0 / (1.0 + D / G));
   end Shell_Tube_Max_P;
   function Shell_Tube_Correction_Factor
     (P, R : Real; Shell_Passes : Natural) return Result
   is
      Check                  : constant Result := Inputs (P, R, Shell_Passes);
      Limit                  : Result;
      D, P1, S, Lo, Num, Den : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      D := 1.0 - R;
      if P = 0.0 or R = 0.0 then
         return Mixed.Value (1.0);
      elsif P >= 1.0 or else P * R >= 1.0 then
         return
           Failure
             (No_Value_Error
                ("P is at or above 1, or P times R is at or above 1"));
      end if;
      if Shell_Passes > 1 then
         Limit := Shell_Tube_Max_P (R, Shell_Passes);
         if not Limit.Ok then
            return Limit;
         elsif P >= Limit.Value then
            return
              Failure
                (No_Value_Error
                   ("P is at or above the largest P of this R and shell count"));
         end if;
      end if;
      P1 := P_Of_One_Shell (P, R, Shell_Passes);
      S := Sqrt (1.0 + R * R);
      Lo := 2.0 - P1 * (R + 1.0 + S);
      if Lo <= 0.0 then
         return
           Failure
             (No_Value_Error
                ("P is at or above the largest P of the 1-2 exchanger"));
      end if;
      Num :=
        (if D = 0.0
         then P1 / (1.0 - P1)
         else Ln_1p (-(P1 * D) / (1.0 - P1 * R)) / (-D));
      Den := Ln_1p (2.0 * P1 * S / Lo);
      return Mixed.Value (S * Num / Den);
   end Shell_Tube_Correction_Factor;
   function Correction_Factor (A : Arrangement; P, R : Real) return Result is
      Check  : constant Result := Inputs (P, R);
      V, Cr  : Real;
      Nc, Na : Result;
   begin
      if not Check.Ok then
         return Check;
      end if;
      case A.Kind is
         when Shell_Tube           =>
            return Shell_Tube_Correction_Factor (P, R, A.Shell_Passes);

         when Crossflow_Both_Mixed =>
            return
              Failure
                (Invalid
                   ("arrangement",
                    "no correction factor for crossflow with both fluids mixed"));

         when Counterflow          =>
            return Mixed.Value (1.0);

         when others               =>
            null;
      end case;
      if P = 0.0 then
         return Mixed.Value (1.0);
      end if;
      V := (if R <= 1.0 then P else P * R);
      Cr := (if R <= 1.0 then R else 1.0 / R);
      if V >= 1.0 then
         return Failure (No_Value_Error ("P times R is at or above 1"));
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
      if not Na.Ok then
         return Na;
      end if;
      return Mixed.Value (Nc.Value / Na.Value);
   end Correction_Factor;
end Ricemath_Correction;
