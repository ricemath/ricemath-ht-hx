with Ricemath_Crossflow_Unmixed;
with Ricemath_Floats;
with Ricemath_Crossflow_Mixed;

package body Ricemath_Crossflow_Inverse
  with SPARK_Mode => Off
is
   --  Floating arithmetic retains the Rust solver's step and stopping order.
   package U is new Ricemath_Crossflow_Unmixed (Real, Types);
   package Math is new Ricemath_Floats (Real);
   use Types;
   package Shared is new Ricemath_Crossflow_Mixed (Real, Types);
   use Shared;
   function Crossflow_Unmixed_Ntu (Effectiveness, Cr : Real) return Result is
      Check : constant Result := Inputs (Effectiveness, Cr, True);
      function At_N (N : Real) return Result
      is (U.Crossflow_Unmixed_Effectiveness (Real'Min (N, Real (1.0e6)), Cr));
      function Root is new Shared.Solve (At_N);
      Largest : Result;
   begin
      if not Check.Ok then
         return Check;
      elsif Effectiveness = 0.0 then
         return Success (0.0);
      elsif Effectiveness = 1.0 then
         return Above_Largest;
      elsif Cr = 0.0 then
         return Success (-Math.Ln_1p (-Effectiveness));
      end if;
      Largest := At_N (Real (1.0e6), Cr);
      return
        (if not Largest.Ok
         then Largest
         elsif Effectiveness >= Largest.Value
         then Above_Largest
         else Root (0.0, 1.0, True, Effectiveness));
   end Crossflow_Unmixed_Ntu;
end Ricemath_Crossflow_Inverse;
