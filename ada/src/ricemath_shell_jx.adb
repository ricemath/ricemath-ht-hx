with Ricemath_Floats;
with Ricemath_Crossflow_Mixed;
with Ricemath_Crossflow_Unmixed;
with Ricemath_Crossflow_Inverse;

package body Ricemath_Shell_Jx is
   use Ricemath_Ht_Hx;
   package Math is new Ricemath_Floats (Real);
   package Mixed is new Ricemath_Crossflow_Mixed (Real, Types);
   package Unmixed is new Ricemath_Crossflow_Unmixed (Real, Types);
   package Inverse is new Ricemath_Crossflow_Inverse (Real, Types);
   use Math, Types;

   function Non_Negative (Name : String; V : Real) return Result
   is (if Is_Finite (V) and then V >= 0.0
       then Success (0.0)
       else Failure (Invalid (Name, "must be finite and at least 0")));

   function Check_Ntu1_R (Ntu1, R : Real) return Result;
   function Check_Ntu1_R (Ntu1, R : Real) return Result is
      C : constant Result := Non_Negative ("ntu1", Ntu1);
   begin
      return (if C.Ok then Non_Negative ("r", R) else C);
   end Check_Ntu1_R;

   function Check_P_R (P, R : Real) return Result;
   function Check_P_R (P, R : Real) return Result is
   begin
      if not (Is_Finite (P) and then P >= 0.0 and then P <= 1.0) then
         return
           Failure
             (Invalid ("p", "must be finite, at least 0 and at most 1"));
      end if;
      return Non_Negative ("r", R);
   end Check_P_R;

   --  (1 - exp(-x)) / x, stable near zero.
   function G (X : Real) return Real;
   function G (X : Real) return Real is
   begin
      if X < 1.0e-8 then
         return 1.0 - X * 0.5;
      end if;
      return -Exp_M1 (-X) / X;
   end G;

   function Counter_P (Ntu, R : Real) return Real;
   function Counter_P (Ntu, R : Real) return Real is
      Ng : Real;
   begin
      if R <= 1.0 then
         Ng := Ntu * G (Ntu * (1.0 - R));
         return Ng / (1.0 + R * Ng);
      end if;
      Ng := Ntu * G (Ntu * (R - 1.0));
      return Ng / (1.0 + Ng);
   end Counter_P;

   function Parallel_P (Ntu, R : Real) return Real
   is (-Exp_M1 (-(Ntu * (1.0 + R))) / (1.0 + R));

   function Counter_Ntu_P (P, R : Real) return Result;
   function Counter_Ntu_P (P, R : Real) return Result is
      D, Z : Real;
   begin
      if P = 0.0 then
         return Success (0.0);
      elsif P >= 1.0 or else R * P >= 1.0 then
         return Mixed.Above_Largest;
      elsif R = 1.0 then
         return Mixed.Value (P / (1.0 - P));
      end if;
      D := 1.0 - R;
      Z := D * P / (1.0 - R * P);
      return Mixed.Value (-Ln_1p (-Z) / D);
   end Counter_Ntu_P;

   --  F = counterflow NTU / shell NTU, one when p is zero.
   function Factor (P, R : Real; Ntu_Of : Result) return Result;
   function Factor (P, R : Real; Ntu_Of : Result) return Result is
      C : Result;
   begin
      if not Ntu_Of.Ok then
         return Ntu_Of;
      end if;
      C := Counter_Ntu_P (P, R);
      if not C.Ok then
         return C;
      end if;
      return Mixed.Value (C.Value / Ntu_Of.Value);
   end Factor;

   function Shell_F_P (Ntu1, R : Real) return Result is
      C : constant Result := Check_Ntu1_R (Ntu1, R);
   begin
      return (if C.Ok then Mixed.Value (Counter_P (Ntu1, R)) else C);
   end Shell_F_P;

   function Shell_F_Ntu1 (P, R : Real) return Result is
      C : constant Result := Check_P_R (P, R);
   begin
      return (if C.Ok then Counter_Ntu_P (P, R) else C);
   end Shell_F_Ntu1;

   function Shell_F_Correction_Factor (P, R : Real) return Result is
      C : Result := Check_P_R (P, R);
   begin
      if not C.Ok then
         return C;
      end if;
      C := Counter_Ntu_P (P, R);
      return (if C.Ok then Success (1.0) else C);
   end Shell_F_Correction_Factor;

   --  J shell.
   function J_P (Ntu1, R : Real) return Real;
   function J_P (Ntu1, R : Real) return Real is
      Rh : constant Real := R * 0.5;
      Pc : constant Real := Counter_P (Ntu1, Rh);
      Pp : constant Real := Parallel_P (Ntu1, Rh);
   begin
      return (Pc + Pp * (1.0 - Rh * Pc)) * 0.5;
   end J_P;

   function J_Ntu1 (P, R : Real) return Result;
   function J_Ntu1 (P, R : Real) return Result is
      Pmax : constant Real := (if R < 2.0 then 2.0 / (2.0 + R) else 1.0 / R);
      function Eval (X : Real) return Result
      is (Success (J_P (X, R)));
      function Run is new Mixed.Solve (Eval);
   begin
      if P = 0.0 then
         return Success (0.0);
      elsif P >= Pmax then
         return Mixed.Above_Largest;
      end if;
      declare
         S : constant Result := Run (0.0, 1.0, True, P);
      begin
         return (if S.Ok then Mixed.Value (S.Value) else S);
      end;
   end J_Ntu1;

   function Shell_J_P (Ntu1, R : Real) return Result is
      C : constant Result := Check_Ntu1_R (Ntu1, R);
   begin
      return (if C.Ok then Mixed.Value (J_P (Ntu1, R)) else C);
   end Shell_J_P;

   function Shell_J_Ntu1 (P, R : Real) return Result is
      C : constant Result := Check_P_R (P, R);
   begin
      return (if C.Ok then J_Ntu1 (P, R) else C);
   end Shell_J_Ntu1;

   function Shell_J_Correction_Factor (P, R : Real) return Result is
      C : constant Result := Check_P_R (P, R);
   begin
      if not C.Ok then
         return C;
      elsif P = 0.0 then
         return Success (1.0);
      end if;
      return Factor (P, R, J_Ntu1 (P, R));
   end Shell_J_Correction_Factor;

   --  X shell.
   function X_P (Ntu1, R : Real) return Result;
   function X_P (Ntu1, R : Real) return Result is
   begin
      if R <= 1.0 then
         return Unmixed.Crossflow_Unmixed_Effectiveness (Ntu1, R);
      end if;
      declare
         E : constant Result :=
           Unmixed.Crossflow_Unmixed_Effectiveness (Ntu1 * R, 1.0 / R);
      begin
         return (if E.Ok then Success (E.Value / R) else E);
      end;
   end X_P;

   function X_Ntu1 (P, R : Real) return Result;
   function X_Ntu1 (P, R : Real) return Result is
   begin
      if R <= 1.0 then
         return Inverse.Crossflow_Unmixed_Ntu (P, R);
      elsif P * R > 1.0 then
         return Mixed.Above_Largest;
      end if;
      declare
         N : constant Result := Inverse.Crossflow_Unmixed_Ntu (P * R, 1.0 / R);
      begin
         return (if N.Ok then Success (N.Value / R) else N);
      end;
   end X_Ntu1;

   function Shell_X_P (Ntu1, R : Real) return Result is
      C : constant Result := Check_Ntu1_R (Ntu1, R);
   begin
      return (if C.Ok then X_P (Ntu1, R) else C);
   end Shell_X_P;

   function Shell_X_Ntu1 (P, R : Real) return Result is
      C : constant Result := Check_P_R (P, R);
   begin
      return (if C.Ok then X_Ntu1 (P, R) else C);
   end Shell_X_Ntu1;

   function Shell_X_Correction_Factor (P, R : Real) return Result is
      C : constant Result := Check_P_R (P, R);
   begin
      if not C.Ok then
         return C;
      elsif P = 0.0 then
         return Success (1.0);
      end if;
      return Factor (P, R, X_Ntu1 (P, R));
   end Shell_X_Correction_Factor;
end Ricemath_Shell_Jx;
