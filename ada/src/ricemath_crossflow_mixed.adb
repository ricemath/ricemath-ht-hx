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
   type Mixing is (Cmax, Cmin, Both);
   function Forward (Ntu, Cr : Real; Mode : Mixing) return Types.Result;
   function Forward (Ntu, Cr : Real; Mode : Mixing) return Types.Result is
      Check       : constant Types.Result := Inputs (Ntu, Cr);
      A, C, H, T2 : Real;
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
         T2 := Ntu * Ntu;
         H :=
           ((((1.0
               / From_F64 (47_900_160.0)
               * T2
               - 1.0 / From_F64 (1_209_600.0))
              * T2
              + 1.0 / From_F64 (30_240.0))
             * T2
             - 1.0 / From_F64 (720.0))
            * T2
            + 1.0 / From_F64 (12.0))
           * Ntu
           + Half;
      else
         H := 1.0 / (-Exp_M1 (-Ntu)) - 1.0 / Ntu;
      end if;
      return Value (1.0 / (H + C));
   end Forward;
   function Crossflow_Cmax_Mixed_Effectiveness
     (Ntu, Cr : Real) return Types.Result
   is (Forward (Ntu, Cr, Cmax));
   function Crossflow_Cmin_Mixed_Effectiveness
     (Ntu, Cr : Real) return Types.Result
   is (Forward (Ntu, Cr, Cmin));
   function Crossflow_Both_Mixed_Effectiveness
     (Ntu, Cr : Real) return Types.Result
   is (Forward (Ntu, Cr, Both));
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
   function Inverse
     (Effectiveness, Cr : Real; Mode : Mixing) return Types.Result;
   function Inverse
     (Effectiveness, Cr : Real; Mode : Mixing) return Types.Result
   is
      Check : constant Types.Result := Inputs (Effectiveness, Cr, True);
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
   function Crossflow_Cmax_Mixed_Ntu
     (Effectiveness, Cr : Real) return Types.Result
   is (Inverse (Effectiveness, Cr, Cmax));
   function Crossflow_Cmin_Mixed_Ntu
     (Effectiveness, Cr : Real) return Types.Result
   is (Inverse (Effectiveness, Cr, Cmin));

   type Ends is array (Boolean) of Real;
   type Bracket is record
      X, G, W          : Ends;
      Width_0, Width_1 : Real;
   end record;
   function Narrow (B : Bracket) return Boolean
   is (B.X (True) - B.X (False)
       <= 2.0 * Epsilon * Real'Max (abs B.X (False), abs B.X (True)));
   function Best (B : Bracket) return Types.Result
   is (Value (B.X (abs B.G (False) > abs B.G (True))));
   generic
      with function Evaluate (X : Real) return Types.Result;
   function Refine (B : in out Bracket; Target : Real) return Types.Result;
   function Refine (B : in out Bracket; Target : Real) return Types.Result is
      X, Width, Gx : Real;
      Negative     : constant Boolean := B.G (False) < 0.0;
      Side, Last   : Boolean := False;
      Moved        : Boolean := False;
      R            : Types.Result;
   begin
      for Step in 1 .. 200 loop
         exit when Narrow (B);
         Width := B.X (True) - B.X (False);
         X := B.X (True) - B.W (True) * (Width / (B.W (True) - B.W (False)));
         if not (X > B.X (False) and X < B.X (True))
           or Width > Half * B.Width_0
         then
            X := B.X (False) + Width * Half;
         end if;
         B.Width_0 := B.Width_1;
         B.Width_1 := Width;
         exit when X <= B.X (False) or X >= B.X (True);
         R := Evaluate (X);
         if not R.Ok then
            return R;
         elsif R.Value = Target then
            return Value (X);
         end if;
         Gx := R.Value - Target;
         Side := (Gx < 0.0) /= Negative;
         B.X (Side) := X;
         B.G (Side) := Gx;
         B.W (Side) := Gx;
         if Moved and then Last = Side then
            B.W (not Side) := B.W (not Side) * Half;
         end if;
         Last := Side;
         Moved := True;
      end loop;
      if Narrow (B)
        or B.X (False) + (B.X (True) - B.X (False)) * Half <= B.X (False)
      then
         return Best (B);
      end if;
      return
        Types.Failure
          (No_Convergence_Error
             ("the bracketing solver reached its step limit"));
   end Refine;
   generic
      with function Evaluate (X : Real) return Types.Result;
   function Solve
     (Lo, Hi : Real; Grow : Boolean; Target : Real) return Types.Result;
   function Solve
     (Lo, Hi : Real; Grow : Boolean; Target : Real) return Types.Result
   is
      B     : Bracket := (X => [Lo, Hi], others => <>);
      L     : Types.Result := Evaluate (Lo);
      R     : Types.Result;
      Steps : Natural := 0;
      function Finish is new Refine (Evaluate);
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
         if not Grow or Steps > 2200 or B.X (True) > Max_Value / 2.0 then
            return
              Types.Failure
                (No_Value_Error ("no value of the branch gives the target"));
         end if;
         B.X (False) := B.X (True);
         L := R;
         B.X (True) := B.X (True) * 2.0;
         R := Evaluate (B.X (True));
      end loop;
      if not R.Ok then
         return R;
      elsif L.Value = Target then
         return Value (B.X (False));
      elsif R.Value = Target then
         return Value (B.X (True));
      end if;
      B.G := [L.Value - Target, R.Value - Target];
      B.W := B.G;
      B.Width_0 := B.X (True) - B.X (False);
      B.Width_1 := B.Width_0;
      return Finish (B, Target);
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
