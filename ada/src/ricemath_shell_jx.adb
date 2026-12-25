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

   --  J shell with two tube passes.
   J2_Ntu_Max   : constant Real := 50.0;
   J2_Stiff_Max : constant Real := 60.0;
   type Mat3 is array (1 .. 3, 1 .. 3) of Real;

   function Mat_Mul (A, B : Mat3) return Mat3;
   function Mat_Mul (A, B : Mat3) return Mat3 is
      C : Mat3;
      S : Real;
   begin
      for I in 1 .. 3 loop
         for J in 1 .. 3 loop
            S := 0.0;
            for K in 1 .. 3 loop
               S := S + A (I, K) * B (K, J);
            end loop;
            C (I, J) := S;
         end loop;
      end loop;
      return C;
   end Mat_Mul;

   function Expm3 (A : Mat3) return Mat3;
   function Expm3 (A : Mat3) return Mat3 is
      Norm, Scale, K : Real := 0.0;
      Squarings      : Natural := 0;
      X, Sum, Term   : Mat3;
      Ident          : constant Mat3 :=
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
   begin
      for I in 1 .. 3 loop
         declare
            S : constant Real := abs A (I, 1) + abs A (I, 2) + abs A (I, 3);
         begin
            if S > Norm then
               Norm := S;
            end if;
         end;
      end loop;
      Scale := 1.0;
      while Norm * Scale > 0.5 loop
         Scale := Scale * 0.5;
         Squarings := Squarings + 1;
      end loop;
      X := A;
      for I in 1 .. 3 loop
         for J in 1 .. 3 loop
            X (I, J) := X (I, J) * Scale;
         end loop;
      end loop;
      Sum := Ident;
      Term := Ident;
      K := 1.0;
      for Step in 1 .. 24 loop
         Term := Mat_Mul (Term, X);
         for I in 1 .. 3 loop
            for J in 1 .. 3 loop
               Term (I, J) := Term (I, J) / K;
               Sum (I, J) := Sum (I, J) + Term (I, J);
            end loop;
         end loop;
         K := K + 1.0;
      end loop;
      for Step in 1 .. Squarings loop
         Sum := Mat_Mul (Sum, Sum);
      end loop;
      return Sum;
   end Expm3;

   function J2_P (Ntu1, R : Real) return Real;
   function J2_P (Ntu1, R : Real) return Real is
      A  : constant Real := Ntu1 * R * 0.5;
      N  : constant Real := Ntu1;
      Z  : constant Real := 0.0;
      Ma : constant Mat3 :=
        Expm3
          ([[A * 0.5, Z, -A * 0.5],
            [Z, -A * 0.5, A * 0.5],
            [N * 0.5, N * 0.5, -N]]);
      Mb : constant Mat3 :=
        Expm3
          ([[-A * 0.5, Z, A * 0.5],
            [Z, A * 0.5, -A * 0.5],
            [N * 0.5, N * 0.5, -N]]);
      A11 : constant Real := Ma (1, 1);
      A12 : constant Real := Ma (1, 2);
      B1  : constant Real := -Ma (1, 3);
      A21 : constant Real := Mb (2, 1) - Mb (1, 1);
      A22 : constant Real := Mb (2, 2) - Mb (1, 2);
      B2  : constant Real := Mb (1, 3) - Mb (2, 3);
      Det : constant Real := A11 * A22 - A12 * A21;
      T1m : constant Real := (B1 * A22 - A12 * B2) / Det;
      T2m : constant Real := (A11 * B2 - A21 * B1) / Det;
      Sa  : constant Real := Ma (3, 1) * T1m + Ma (3, 2) * T2m + Ma (3, 3);
      Sb  : constant Real := Mb (3, 1) * T1m + Mb (3, 2) * T2m + Mb (3, 3);
   begin
      return 1.0 - (Sa + Sb) * 0.5;
   end J2_P;

   function J2_Check (Ntu1, R : Real) return Result;
   function J2_Check (Ntu1, R : Real) return Result is
      C : constant Result := Check_Ntu1_R (Ntu1, R);
   begin
      if not C.Ok then
         return C;
      elsif Ntu1 > J2_Ntu_Max then
         return
           Failure
             (Invalid
                ("ntu1",
                 "must be at most 50 for the J shell with two tube passes"));
      elsif Ntu1 * (1.0 + R) > J2_Stiff_Max then
         return
           Failure
             (Invalid
                ("ntu1",
                 "ntu1 (1 + r) must be at most 60 for the J shell with two tube passes"));
      end if;
      return Success (0.0);
   end J2_Check;

   procedure J2_Peak (R : Real; X_Peak, P_Peak : out Real);
   procedure J2_Peak (R : Real; X_Peak, P_Peak : out Real) is
      Gold   : constant Real := Real (0.618_033_988_749_894_9);
      Top    : constant Real :=
        Minimum (J2_Ntu_Max, J2_Stiff_Max / (1.0 + R));
      Lo     : Real := 0.0;
      Hi     : Real := Top;
      X1     : Real := Hi - Gold * (Hi - Lo);
      X2     : Real := Lo + Gold * (Hi - Lo);
      F1     : Real := J2_P (X1, R);
      F2     : Real := J2_P (X2, R);
   begin
      for Step in 1 .. 80 loop
         if F1 < F2 then
            Lo := X1;
            X1 := X2;
            F1 := F2;
            X2 := Lo + Gold * (Hi - Lo);
            F2 := J2_P (X2, R);
         else
            Hi := X2;
            X2 := X1;
            F2 := F1;
            X1 := Hi - Gold * (Hi - Lo);
            F1 := J2_P (X1, R);
         end if;
      end loop;
      X_Peak := (Lo + Hi) * 0.5;
      P_Peak := J2_P (X_Peak, R);
   end J2_Peak;

   function J2_Ntu1 (P, R : Real) return Result;
   function J2_Ntu1 (P, R : Real) return Result is
      X_Peak, P_Peak : Real;
      function Eval (X : Real) return Result
      is (Success (J2_P (X, R)));
      function Run is new Mixed.Solve (Eval);
   begin
      if P = 0.0 then
         return Success (0.0);
      end if;
      J2_Peak (R, X_Peak, P_Peak);
      if P >= P_Peak then
         return Mixed.Above_Largest;
      end if;
      declare
         S : constant Result := Run (0.0, X_Peak, False, P);
      begin
         return (if S.Ok then Mixed.Value (S.Value) else S);
      end;
   end J2_Ntu1;

   function Shell_J2_P (Ntu1, R : Real) return Result is
      C : constant Result := J2_Check (Ntu1, R);
   begin
      return (if C.Ok then Mixed.Value (J2_P (Ntu1, R)) else C);
   end Shell_J2_P;

   function Shell_J2_Ntu1 (P, R : Real) return Result is
      C : constant Result := Check_P_R (P, R);
   begin
      return (if C.Ok then J2_Ntu1 (P, R) else C);
   end Shell_J2_Ntu1;

   function Shell_J2_Correction_Factor (P, R : Real) return Result is
      C : constant Result := Check_P_R (P, R);
   begin
      if not C.Ok then
         return C;
      elsif P = 0.0 then
         return Success (1.0);
      end if;
      return Factor (P, R, J2_Ntu1 (P, R));
   end Shell_J2_Correction_Factor;
end Ricemath_Shell_Jx;
