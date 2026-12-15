with Ricemath_Crossflow_Unmixed;
with Ricemath_Floats;

package body Ricemath_Crossflow_Inverse
  with SPARK_Mode => Off
is
   --  Floating arithmetic retains the Rust solver's step and stopping order.
   package U is new Ricemath_Crossflow_Unmixed (Real, Types);
   package Math is new Ricemath_Floats (Real);
   use Types;
   use Ricemath_Ht_Hx;
   type Ends is array (0 .. 1) of Real;
   type Bracket is record
      X    : Ends := [0.0, 1.0];
      G, W : Ends;
   end record;
   function At_N (N, Cr : Real) return Result
   is (U.Crossflow_Unmixed_Effectiveness (Real'Min (N, Real (1.0e6)), Cr));
   function Narrow (B : Bracket) return Boolean
   is (B.X (1) - B.X (0)
       <= 2.0 * Math.Epsilon * Real'Max (abs B.X (0), abs B.X (1)));
   function Best (B : Bracket) return Result
   is (Success (B.X ((if abs B.G (0) <= abs B.G (1) then 0 else 1))));
   function Refine (Initial : Bracket; Target, Cr : Real) return Result;
   function Refine (Initial : Bracket; Target, Cr : Real) return Result is
      B            : Bracket := Initial;
      Old          : Real := B.X (1) - B.X (0);
      Prev         : Real := Old;
      Width, X, Gx : Real;
      Last         : Integer := -1;
      Side         : Integer range 0 .. 1;
      Negative     : constant Boolean := B.G (0) < 0.0;
      R            : Result;
   begin
      for Step in 1 .. 200 loop
         exit when Narrow (B);
         Width := B.X (1) - B.X (0);
         X := B.X (1) - B.W (1) * (Width / (B.W (1) - B.W (0)));
         if not (X > B.X (0) and X < B.X (1)) or Width > 0.5 * Old then
            X := B.X (0) + Width * 0.5;
         end if;
         Old := Prev;
         Prev := Width;
         exit when X <= B.X (0) or X >= B.X (1);
         R := At_N (X, Cr);
         if not R.Ok then
            return R;
         elsif R.Value = Target then
            return Success (X);
         end if;
         Gx := R.Value - Target;
         Side := (if (Gx < 0.0) = Negative then 0 else 1);
         B.X (Side) := X;
         B.G (Side) := Gx;
         B.W (Side) := Gx;
         if Last = Side then
            B.W (1 - Side) := B.W (1 - Side) * 0.5;
         end if;
         Last := Side;
      end loop;
      return
        (if Narrow (B) or B.X (0) + (B.X (1) - B.X (0)) * 0.5 <= B.X (0)
         then Best (B)
         else
           Failure
             (No_Convergence_Error
                ("the bracketing solver reached its step limit")));
   end Refine;
   function Solve (Target, Cr : Real) return Result;
   function Solve (Target, Cr : Real) return Result is
      B     : Bracket;
      L     : Result := At_N (0.0, Cr);
      R     : Result;
      Steps : Natural := 0;
   begin
      if not L.Ok then
         return L;
      end if;
      R := At_N (1.0, Cr);
      while R.Ok loop
         exit when L.Value <= Target and Target <= R.Value;
         Steps := Steps + 1;
         if Steps > 2200 or B.X (1) > Math.Max_Value / 2.0 then
            return
              Failure
                (No_Value_Error ("no value of the branch gives the target"));
         end if;
         B.X (0) := B.X (1);
         L := R;
         B.X (1) := B.X (1) * 2.0;
         R := At_N (B.X (1), Cr);
      end loop;
      if not R.Ok then
         return R;
      elsif L.Value = Target or R.Value = Target then
         return Success (B.X ((if L.Value = Target then 0 else 1)));
      end if;
      B.G := [L.Value - Target, R.Value - Target];
      B.W := B.G;
      return Refine (B, Target, Cr);
   end Solve;
   function Crossflow_Unmixed_Ntu (Effectiveness, Cr : Real) return Result is
      Reason  : constant String := "must be finite, at least 0 and at most 1";
      function Above return Result
      is (Failure
            (No_Value_Error
               ("the effectiveness is at or above the largest value of the arrangement")));
      Largest : Result;
   begin
      if not Math.Is_Finite (Effectiveness)
        or else Effectiveness < 0.0
        or else Effectiveness > 1.0
      then
         return Failure (Invalid ("effectiveness", Reason));
      elsif not Math.Is_Finite (Cr) or else Cr < 0.0 or else Cr > 1.0 then
         return Failure (Invalid ("cr", Reason));
      elsif Effectiveness = 0.0 then
         return Success (0.0);
      elsif Effectiveness = 1.0 then
         return Above;
      elsif Cr = 0.0 then
         return Success (-Math.Ln_1p (-Effectiveness));
      end if;
      Largest := At_N (Real (1.0e6), Cr);
      return
        (if not Largest.Ok
         then Largest
         elsif Effectiveness >= Largest.Value
         then Above
         else Solve (Effectiveness, Cr));
   end Crossflow_Unmixed_Ntu;
end Ricemath_Crossflow_Inverse;
