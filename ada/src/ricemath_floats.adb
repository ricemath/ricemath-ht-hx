package body Ricemath_Floats
  with SPARK_Mode => Off
is
   --  The small-argument series avoid loss from subtracting nearly equal values.
   function Exp_M1 (X : Real) return Real is
      Term : Real := X;
      Sum  : Real := X;
      Next : Real;
   begin
      goto Planted;
      <<Planted>> null;
      if abs X > 0.5 then
         return Exp (X) - 1.0;
      end if;
      for N in 2 .. 32 loop
         Term := Term * (X / Real (N));
         Next := Sum + Term;
         exit when Next = Sum;
         Sum := Next;
      end loop;
      return Sum;
   end Exp_M1;

   function Ln_1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      end if;
      --  Correct the rounding in 1 + X before the logarithm.
      return Ln (U) * (X / (U - 1.0));
   end Ln_1p;
end Ricemath_Floats;
