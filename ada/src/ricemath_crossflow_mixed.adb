with Ricemath_Floats;

package body Ricemath_Crossflow_Mixed
  with SPARK_Mode => Off
is
   --  Float arithmetic preserves the order of the Rust relations.
   use Ricemath_Ht_Hx;
   package Math is new Ricemath_Floats (Real);
   package Wide is new Ricemath_Floats (Long_Float);
   use Math;
   Range_Reason : constant String :=
     "must be finite, at least 0 and at most 1";
   function Above_Largest return Types.Result
   is (Types.Failure
         (No_Value_Error
            ("the effectiveness is at or above the largest value of the arrangement")));
   function Value (V : Real) return Types.Result
   is (if Is_Finite (V)
       then Types.Success (V)
       else
         Types.Failure
           (No_Value_Error ("the result is not a finite value of the type")));
   function Inputs
     (A, Cr : Real; Inverse : Boolean := False) return Types.Result;
   function Inputs
     (A, Cr : Real; Inverse : Boolean := False) return Types.Result is
   begin
      if not Is_Finite (A) or else A < 0.0 or else (Inverse and then A > 1.0)
      then
         return
           Types.Failure
             (Invalid
                ((if Inverse then "effectiveness" else "ntu"),
                 (if Inverse
                  then Range_Reason
                  else "must be finite and at least 0")));
      elsif not Is_Finite (Cr) or else Cr < 0.0 or else Cr > 1.0 then
         return Types.Failure (Invalid ("cr", Range_Reason));
      end if;
      return Types.Success (0.0);
   end Inputs;
   function Crossflow_Cmax_Mixed_Effectiveness
     (Ntu, Cr : Real) return Types.Result
   is
      Check : constant Types.Result := Inputs (Ntu, Cr);
      A     : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      A := -Exp_M1 (-Ntu);
      if Cr < Epsilon then
         return Value (A);
      end if;
      return Value (-Exp_M1 (-(Cr * A)) / Cr);
   end Crossflow_Cmax_Mixed_Effectiveness;
   function Crossflow_Cmin_Mixed_Effectiveness
     (Ntu, Cr : Real) return Types.Result
   is
      Check : constant Types.Result := Inputs (Ntu, Cr);
      B     : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      if Cr < Epsilon then
         return Value (-Exp_M1 (-Ntu));
      end if;
      B := -Exp_M1 (-(Cr * Ntu));
      return Value (-Exp_M1 (-(B / Cr)));
   end Crossflow_Cmin_Mixed_Effectiveness;
   function Crossflow_Both_Mixed_Effectiveness
     (Ntu, Cr : Real) return Types.Result
   is
      Check       : constant Types.Result := Inputs (Ntu, Cr);
      Y, C, H, T2 : Real;
      C1          : constant Real := 1.0 / From_F64 (12.0);
      C3          : constant Real := 1.0 / From_F64 (720.0);
      C5          : constant Real := 1.0 / From_F64 (30_240.0);
      C7          : constant Real := 1.0 / From_F64 (1_209_600.0);
      C9          : constant Real := 1.0 / From_F64 (47_900_160.0);
   begin
      if not Check.Ok then
         return Check;
      end if;
      if Ntu = 0.0 then
         return Value (0.0);
      end if;
      Y := Cr * Ntu;
      C := (if Y = 0.0 then 1.0 / Ntu else Cr / (-Exp_M1 (-Y)));
      if Ntu < 1.0 / From_F64 (8.0) then
         T2 := Ntu * Ntu;
         H := ((((C9 * T2 - C7) * T2 + C5) * T2 - C3) * T2 + C1) * Ntu + Half;
      else
         H := 1.0 / (-Exp_M1 (-Ntu)) - 1.0 / Ntu;
      end if;
      return Value (1.0 / (H + C));
   end Crossflow_Both_Mixed_Effectiveness;
   function Crossflow_Cmax_Mixed_Ntu
     (Effectiveness, Cr : Real) return Types.Result
   is
      Check : constant Types.Result := Inputs (Effectiveness, Cr, True);
      A     : Real := Effectiveness;
   begin
      if not Check.Ok then
         return Check;
      end if;
      if Effectiveness = 0.0 then
         return Value (0.0);
      end if;
      --  Ada Log raises at zero; this endpoint has a>=1 in the Rust relation.
      if Cr * Effectiveness = 1.0 then
         return Above_Largest;
      end if;
      if Cr /= 0.0 then
         A := -Ln_1p (-(Cr * Effectiveness)) / Cr;
      end if;
      if A >= 1.0 then
         return Above_Largest;
      end if;
      return Value (-Ln_1p (-A));
   end Crossflow_Cmax_Mixed_Ntu;
   function Rounded_Product (Cr, W : Long_Float) return Types.Result;
   function Rounded_Product (Cr, W : Long_Float) return Types.Result is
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
   function Wide_Cmin (Effectiveness, Cr : Long_Float) return Types.Result;
   function Wide_Cmin (Effectiveness, Cr : Long_Float) return Types.Result is
      W : constant Long_Float := -Wide.Ln_1p (-Effectiveness);
      B : constant Long_Float := Cr * W;
   begin
      if B >= 1.0 then
         return Rounded_Product (Cr, W);
      end if;
      return Value (Real (-Wide.Ln_1p (-B) / Cr));
   end Wide_Cmin;
   function Crossflow_Cmin_Mixed_Ntu
     (Effectiveness, Cr : Real) return Types.Result
   is
      Check : constant Types.Result := Inputs (Effectiveness, Cr, True);
      W, B  : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      if Effectiveness = 0.0 then
         return Value (0.0);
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
   end Crossflow_Cmin_Mixed_Ntu;

   type Bracket is record
      Lo, Hi, G_Lo, G_Hi, W_Lo, W_Hi, Width_0, Width_1 : Real := 0.0;
      Last_End                                         : Integer := 0;
   end record;
   function Narrow (B : Bracket) return Boolean
   is (B.Hi - B.Lo <= 2.0 * Epsilon * Real'Max (abs B.Lo, abs B.Hi));
   function Best (B : Bracket) return Types.Result
   is (Value ((if abs B.G_Lo <= abs B.G_Hi then B.Lo else B.Hi)));
   procedure Move_End (B : in out Bracket; X, Gx : Real; Negative : Boolean);
   procedure Move_End (B : in out Bracket; X, Gx : Real; Negative : Boolean) is
   begin
      if (Gx < 0.0) = Negative then
         B.Lo := X;
         B.G_Lo := Gx;
         B.W_Lo := Gx;
         if B.Last_End = -1 then
            B.W_Hi := B.W_Hi * Half;
         end if;
         B.Last_End := -1;
      else
         B.Hi := X;
         B.G_Hi := Gx;
         B.W_Hi := Gx;
         if B.Last_End = 1 then
            B.W_Lo := B.W_Lo * Half;
         end if;
         B.Last_End := 1;
      end if;
   end Move_End;
   generic
      with function Evaluate (X : Real) return Types.Result;
   function Refine_Steps
     (B : in out Bracket; Target : Real) return Types.Result;
   function Refine_Steps
     (B : in out Bracket; Target : Real) return Types.Result
   is
      X, Width, Gx : Real;
      Negative     : constant Boolean := B.G_Lo < 0.0;
      R            : Types.Result;
   begin
      for Step in 1 .. 200 loop
         exit when Narrow (B);
         Width := B.Hi - B.Lo;
         X := B.Hi - B.W_Hi * (Width / (B.W_Hi - B.W_Lo));
         if not (X > B.Lo and X < B.Hi) or Width > Half * B.Width_0 then
            X := B.Lo + Width * Half;
         end if;
         B.Width_0 := B.Width_1;
         B.Width_1 := Width;
         exit when X <= B.Lo or X >= B.Hi;
         R := Evaluate (X);
         if not R.Ok then
            return R;
         elsif R.Value = Target then
            return Value (X);
         end if;
         Gx := R.Value - Target;
         Move_End (B, X, Gx, Negative);
      end loop;
      if Narrow (B) or B.Lo + (B.Hi - B.Lo) * Half <= B.Lo then
         return Best (B);
      end if;
      return
        Types.Failure
          (No_Convergence_Error
             ("the bracketing solver reached its step limit"));
   end Refine_Steps;
   generic
      with function Evaluate (X : Real) return Types.Result;
   function Solve
     (Lo, Hi : Real; Grow : Boolean; Target : Real) return Types.Result;
   function Solve
     (Lo, Hi : Real; Grow : Boolean; Target : Real) return Types.Result
   is
      B     : Bracket := (Lo => Lo, Hi => Hi, others => <>);
      L     : Types.Result := Evaluate (Lo);
      R     : Types.Result;
      Steps : Natural := 0;
      function Refine is new Refine_Steps (Evaluate);
   begin
      if not L.Ok then
         return L;
      end if;
      R := Evaluate (Hi);
      if not R.Ok then
         return R;
      end if;
      while not ((L.Value <= Target and Target <= R.Value)
                 or (R.Value <= Target and Target <= L.Value))
      loop
         Steps := Steps + 1;
         if not Grow or Steps > 2200 or B.Hi > Max_Value / 2.0 then
            return
              Types.Failure
                (No_Value_Error ("no value of the branch gives the target"));
         end if;
         B.Lo := B.Hi;
         L := R;
         B.Hi := B.Hi * 2.0;
         R := Evaluate (B.Hi);
         if not R.Ok then
            return R;
         end if;
      end loop;
      if L.Value = Target then
         return Value (B.Lo);
      elsif R.Value = Target then
         return Value (B.Hi);
      end if;
      B.G_Lo := L.Value - Target;
      B.G_Hi := R.Value - Target;
      B.W_Lo := B.G_Lo;
      B.W_Hi := B.G_Hi;
      B.Width_0 := B.Hi - B.Lo;
      B.Width_1 := B.Width_0;
      return Refine (B, Target);
   end Solve;
   function Crossflow_Both_Mixed_Peak (Cr : Real) return Peak_Result is
      Check : constant Types.Result := Inputs (0.0, Cr);
      function Derivative (N : Real) return Types.Result;
      function Derivative (N : Real) return Types.Result is
         T         : constant Real := Cr * N;
         H1, T2, A : Real;
      begin
         if T < 1.0 / From_F64 (8.0) then
            T2 := T * T;
            H1 :=
              ((((From_F64 (9.0 / 47_900_160.0)
                  * T2
                  - From_F64 (7.0 / 1_209_600.0))
                 * T2
                 + From_F64 (5.0 / 30_240.0))
                * T2
                - From_F64 (3.0 / 720.0))
               * T2)
              + From_F64 (1.0 / 12.0);
         else
            A := -Exp_M1 (-T);
            H1 := (1.0 / T) * (1.0 / T) - Exp (-T) / (A * A);
         end if;
         return
           Value (Ln (Cr) + Half * Ln (H1) + N * Half + Ln (-Exp_M1 (-N)));
      end Derivative;
      function Root is new Solve (Derivative);
      N, E  : Types.Result;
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
   function Crossflow_Both_Mixed_Ntu
     (Effectiveness, Cr : Real) return Types.Result
   is
      Check : constant Types.Result := Inputs (Effectiveness, Cr, True);
      P     : Peak_Result;
      function Forward (N : Real) return Types.Result
      is (Crossflow_Both_Mixed_Effectiveness (N, Cr));
      function Root is new Solve (Forward);
   begin
      if not Check.Ok then
         return Check;
      end if;
      if Cr = 0.0 or Effectiveness = 0.0 then
         if Effectiveness = 1.0 then
            return
              Types.Failure
                (No_Value_Error
                   ("the result is not a finite value of the type"));
         end if;
         return Value (-Ln_1p (-Effectiveness));
      end if;
      P := Crossflow_Both_Mixed_Peak (Cr);
      if not P.Ok then
         return Types.Failure (P.Failure);
      elsif Effectiveness >= P.Effectiveness then
         return Above_Largest;
      end if;
      return Root (0.0, P.Ntu, False, Effectiveness);
   end Crossflow_Both_Mixed_Ntu;
end Ricemath_Crossflow_Mixed;
