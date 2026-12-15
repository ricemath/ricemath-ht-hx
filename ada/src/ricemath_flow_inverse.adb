with Ricemath_Floats;
with Ricemath_Crossflow_Mixed;

package body Ricemath_Flow_Inverse
  with SPARK_Mode => Off
is
   --  Floating operations retain the Rust order.
   package Math is new Ricemath_Floats (Real);
   use Math;
   use Types;
   package Shared is new Ricemath_Crossflow_Mixed (Real, Types);
   use Shared;
   function Compute (E, Cr : Real; Parallel : Boolean) return Result;
   function Compute (E, Cr : Real; Parallel : Boolean) return Result is
      Check : constant Result := Inputs (E, Cr, True);
      S     : constant Real := 1.0 + Cr;
      D     : constant Real := 1.0 - Cr;
      W     : Real;
   begin
      if not Check.Ok then
         return Check;
      elsif (if Parallel then E * S >= 1.0 else E = 1.0) then
         return Above_Largest;
      elsif Parallel then
         return Value (-Ln_1p (-(E * S)) / S);
      end if;
      W := E / (1.0 - E);
      return (if D = 0.0 then Value (W) else Value (Ln_1p (W * D) / D));
   end Compute;
   function Counterflow_Ntu (Effectiveness, Cr : Real) return Result
   is (Compute (Effectiveness, Cr, False));
   function Parallel_Flow_Ntu (Effectiveness, Cr : Real) return Result
   is (Compute (Effectiveness, Cr, True));
   function Phase_Change_Ntu (Effectiveness : Real) return Result
   is (Parallel_Flow_Ntu (Effectiveness, 0.0));
end Ricemath_Flow_Inverse;
