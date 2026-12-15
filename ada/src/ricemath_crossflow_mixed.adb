with Ricemath_Floats;

package body Ricemath_Crossflow_Mixed
  with SPARK_Mode => Off
is
   --  Float arithmetic preserves the order of the Rust relations.
   use Ricemath_Ht_Hx;
   package Math is new Ricemath_Floats (Real);
   package Wide is new Ricemath_Floats (Long_Float);
   use Math;
   use Types;
   Range_Reason : constant String :=
     "must be finite, at least 0 and at most 1";
   function Above_Largest return Result
   is (Failure
         (No_Value_Error
            ("the effectiveness is at or above the largest value of the arrangement")));
   Nonfinite    : constant Error :=
     No_Value_Error ("the result is not a finite value of the type");
   function Value (V : Real) return Result
   is (if Is_Finite (V) then Success (V) else Failure (Nonfinite));
   function Inputs (A, Cr : Real; Inverse : Boolean := False) return Result
   is (if not Is_Finite (A) or else A < 0.0 or else (Inverse and then A > 1.0)
       then
         Failure
           (Invalid
              ((if Inverse then "effectiveness" else "ntu"),
               (if Inverse
                then Range_Reason
                else "must be finite and at least 0")))
       elsif not Is_Finite (Cr) or else Cr < 0.0 or else Cr > 1.0
       then Failure (Invalid ("cr", Range_Reason))
       else Success (0.0));
   type Mixing is (Cmax, Cmin, Both);
   type Coefficients is array (1 .. 5) of Real;
   function Polynomial (T : Real; C : Coefficients) return Real;
   function Polynomial (T : Real; C : Coefficients) return Real is
      T2 : constant Real := T * T;
      H  : Real := C (5);
   begin
      for I in reverse 1 .. 4 loop
         H := H * T2 + C (I);
      end loop;
      return H;
   end Polynomial;
   function Forward (Ntu, Cr : Real; Mode : Mixing) return Result;
   function Forward (Ntu, Cr : Real; Mode : Mixing) return Result is
      Check   : constant Result := Inputs (Ntu, Cr);
      A, C, H : Real;
   begin
      if not Check.Ok then
         return Check;
      elsif Mode /= Both then
         A := -Exp_M1 (-Ntu);
         if Cr < Epsilon then
            return Value (A);
         elsif Mode = Cmax then
            return Value (-Exp_M1 (-(Cr * A)) / Cr);
         end if;
         return Value (-Exp_M1 (-(-Exp_M1 (-(Cr * Ntu)) / Cr)));
      elsif Ntu = 0.0 then
         return Value (0.0);
      end if;
      A := Cr * Ntu;
      C := (if A = 0.0 then 1.0 / Ntu else Cr / (-Exp_M1 (-A)));
      if Ntu < 1.0 / From_F64 (8.0) then
         H :=
           Polynomial
             (Ntu,
              [1.0 / From_F64 (12.0),
               -1.0 / From_F64 (720.0),
               1.0 / From_F64 (30_240.0),
               -1.0 / From_F64 (1_209_600.0),
               1.0 / From_F64 (47_900_160.0)])
           * Ntu
           + Half;
      else
         H := 1.0 / (-Exp_M1 (-Ntu)) - 1.0 / Ntu;
      end if;
      return Value (1.0 / (H + C));
   end Forward;
   function Crossflow_Cmax_Mixed_Effectiveness (Ntu, Cr : Real) return Result
   is (Forward (Ntu, Cr, Cmax));
   function Crossflow_Cmin_Mixed_Effectiveness (Ntu, Cr : Real) return Result
   is (Forward (Ntu, Cr, Cmin));
   function Crossflow_Both_Mixed_Effectiveness (Ntu, Cr : Real) return Result
   is (Forward (Ntu, Cr, Both));
   function Rounded_Product (Cr, W : Long_Float) return Result;
   function Rounded_Product (Cr, W : Long_Float) return Result is
      Hi    : constant Long_Float := Cr * W;
      Split : constant Long_Float := 134_217_729.0;
      Ca    : constant Long_Float := Split * Cr;
      Ah    : constant Long_Float := Ca - (Ca - Cr);
      Al    : constant Long_Float := Cr - Ah;
      Cb    : constant Long_Float := Split * W;
      Bh    : constant Long_Float := Cb - (Cb - W);
      Bl    : constant Long_Float := W - Bh;
      Lo    : constant Long_Float :=
        Al * Bl - (((Hi - Ah * Bh) - Al * Bh) - Ah * Bl);
      Gap   : constant Long_Float := (1.0 - Hi) - Lo;
   begin
      if Gap > 0.0 then
         return Value (Real (-Wide.Ln (Gap) / Cr));
      elsif Gap = 0.0 then
         return Value (Real (-Wide.Ln (Wide.Epsilon * Wide.Half) / Cr));
      end if;
      return Above_Largest;
   end Rounded_Product;
   function Wide_Cmin (Effectiveness, Cr : Long_Float) return Result;
   function Wide_Cmin (Effectiveness, Cr : Long_Float) return Result is
      W : constant Long_Float := -Wide.Ln_1p (-Effectiveness);
      B : constant Long_Float := Cr * W;
   begin
      if B >= 1.0 then
         return Rounded_Product (Cr, W);
      end if;
      return Value (Real (-Wide.Ln_1p (-B) / Cr));
   end Wide_Cmin;
   function Inverse (Effectiveness, Cr : Real; Mode : Mixing) return Result;
   function Inverse (Effectiveness, Cr : Real; Mode : Mixing) return Result is
      Check : constant Result := Inputs (Effectiveness, Cr, True);
      W, B  : Real;
   begin
      if not Check.Ok then
         return Check;
      elsif Effectiveness = 0.0 then
         return Value (0.0);
      elsif Mode = Cmax then
         if Cr * Effectiveness = 1.0 then
            return Above_Largest;
         end if;
         B :=
           (if Cr = 0.0
            then Effectiveness
            else -Ln_1p (-(Cr * Effectiveness)) / Cr);
         return (if B >= 1.0 then Above_Largest else Value (-Ln_1p (-B)));
      elsif Effectiveness = 1.0 then
         return Above_Largest;
      elsif Cr = 0.0 then
         return Value (-Ln_1p (-Effectiveness));
      end if;
      W := -Ln_1p (-Effectiveness);
      B := Cr * W;
      if B >= 1.0 and Mantissa_Digits = 24 then
         return Wide_Cmin (Long_Float (Effectiveness), Long_Float (Cr));
      elsif B >= 1.0 then
         return Rounded_Product (Long_Float (Cr), Long_Float (W));
      end if;
      return Value (-Ln_1p (-B) / Cr);
   end Inverse;
   function Crossflow_Cmax_Mixed_Ntu (Effectiveness, Cr : Real) return Result
   is (Inverse (Effectiveness, Cr, Cmax));
   function Crossflow_Cmin_Mixed_Ntu (Effectiveness, Cr : Real) return Result
   is (Inverse (Effectiveness, Cr, Cmin));

   subtype End_Id is Integer range 0 .. 1;
   type Ends is array (End_Id) of Real;
   generic
      with function Evaluate (X : Real) return Result;
   function Solve (Lo, Hi : Real; Grow : Boolean; Target : Real) return Result;
   function Solve (Lo, Hi : Real; Grow : Boolean; Target : Real) return Result
   is
      X                                             : Ends := [Lo, Hi];
      G, W                                          : Ends;
      Old_Width, Prev_Width, Width, Trial, Residual : Real;
      L                                             : Result := Evaluate (Lo);
      R                                             : Result;
      Steps                                         : Natural := 0;
      Side                                          : End_Id;
      Last                                          : Integer := -1;
      Negative                                      : Boolean;
      function Narrow return Boolean
      is (X (1) - X (0) <= 2.0 * Epsilon * Real'Max (abs X (0), abs X (1)));
      function Best return Result
      is (Value (X ((if abs G (0) <= abs G (1) then 0 else 1))));
   begin
      if not L.Ok then
         return L;
      end if;
      R := Evaluate (Hi);
      while R.Ok loop
         exit when
           Real'Min (L.Value, R.Value) <= Target
           and Target <= Real'Max (L.Value, R.Value);
         Steps := Steps + 1;
         if not Grow or Steps > 2200 or X (1) > Max_Value / 2.0 then
            return
              Failure
                (No_Value_Error ("no value of the branch gives the target"));
         end if;
         X (0) := X (1);
         L := R;
         X (1) := X (1) * 2.0;
         R := Evaluate (X (1));
      end loop;
      if not R.Ok then
         return R;
      elsif L.Value = Target or R.Value = Target then
         return Value (X ((if L.Value = Target then 0 else 1)));
      end if;
      G := [L.Value - Target, R.Value - Target];
      W := G;
      Negative := G (0) < 0.0;
      Old_Width := X (1) - X (0);
      Prev_Width := Old_Width;
      for Step in 1 .. 200 loop
         exit when Narrow;
         Width := X (1) - X (0);
         Trial := X (1) - W (1) * (Width / (W (1) - W (0)));
         if not (Trial > X (0) and Trial < X (1)) or Width > Half * Old_Width
         then
            Trial := X (0) + Width * Half;
         end if;
         Old_Width := Prev_Width;
         Prev_Width := Width;
         exit when Trial <= X (0) or Trial >= X (1);
         R := Evaluate (Trial);
         if not R.Ok then
            return R;
         elsif R.Value = Target then
            return Value (Trial);
         end if;
         Residual := R.Value - Target;
         Side := (if (Residual < 0.0) = Negative then 0 else 1);
         X (Side) := Trial;
         G (Side) := Residual;
         W (Side) := Residual;
         if Last = Side then
            W (1 - Side) := W (1 - Side) * Half;
         end if;
         Last := Side;
      end loop;
      return
        (if Narrow or X (0) + (X (1) - X (0)) * Half <= X (0)
         then Best
         else
           Failure
             (No_Convergence_Error
                ("the bracketing solver reached its step limit")));
   end Solve;
   function Crossflow_Both_Mixed_Peak (Cr : Real) return Peak_Result is
      Check : constant Result := Inputs (0.0, Cr);
      function Derivative (N : Real) return Result;
      function Derivative (N : Real) return Result is
         T     : constant Real := Cr * N;
         H1, A : Real;
      begin
         if T < 1.0 / From_F64 (8.0) then
            H1 :=
              Polynomial
                (T,
                 [From_F64 (1.0 / 12.0),
                  -From_F64 (3.0 / 720.0),
                  From_F64 (5.0 / 30_240.0),
                  -From_F64 (7.0 / 1_209_600.0),
                  From_F64 (9.0 / 47_900_160.0)]);
         else
            A := -Exp_M1 (-T);
            H1 := (1.0 / T) * (1.0 / T) - Exp (-T) / (A * A);
         end if;
         return
           Value (Ln (Cr) + Half * Ln (H1) + N * Half + Ln (-Exp_M1 (-N)));
      end Derivative;
      function Root is new Solve (Derivative);
      N, E  : Result;
   begin
      if not Check.Ok then
         return (Ok => False, Failure => Check.Failure);
      elsif Cr = 0.0 then
         return (Ok => False, Failure => Above_Largest.Failure);
      end if;
      N := Root (1.0, 2.0, True, 0.0);
      if not N.Ok then
         return (Ok => False, Failure => N.Failure);
      end if;
      E := Crossflow_Both_Mixed_Effectiveness (N.Value, Cr);
      if not E.Ok then
         return (Ok => False, Failure => E.Failure);
      end if;
      return (Ok => True, Ntu => N.Value, Effectiveness => E.Value);
   end Crossflow_Both_Mixed_Peak;
   function Crossflow_Both_Mixed_Ntu (Effectiveness, Cr : Real) return Result
   is
      Check : constant Result := Inputs (Effectiveness, Cr, True);
      P     : Peak_Result;
      function Forward (N : Real) return Result
      is (Crossflow_Both_Mixed_Effectiveness (N, Cr));
      function Root is new Solve (Forward);
   begin
      if not Check.Ok then
         return Check;
      end if;
      if Cr = 0.0 or Effectiveness = 0.0 then
         if Effectiveness = 1.0 then
            return
              Failure
                (No_Value_Error
                   ("the result is not a finite value of the type"));
         end if;
         return Value (-Ln_1p (-Effectiveness));
      end if;
      P := Crossflow_Both_Mixed_Peak (Cr);
      if not P.Ok then
         return Failure (P.Failure);
      elsif Effectiveness >= P.Effectiveness then
         return Above_Largest;
      end if;
      return Root (0.0, P.Ntu, False, Effectiveness);
   end Crossflow_Both_Mixed_Ntu;
end Ricemath_Crossflow_Mixed;
