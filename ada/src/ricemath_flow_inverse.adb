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
   function Counterflow_Ntu (Effectiveness, Cr : Real) return Result is
      Check : constant Result := Inputs (Effectiveness, Cr, True);
      W, D  : Real;
   begin
      if not Check.Ok then
         return Check;
      elsif Effectiveness = 1.0 then
         return Above_Largest;
      end if;
      W := Effectiveness / (1.0 - Effectiveness);
      D := 1.0 - Cr;
      return (if D = 0.0 then Value (W) else Value (Ln_1p (W * D) / D));
   end Counterflow_Ntu;
   function Parallel_Flow_Ntu (Effectiveness, Cr : Real) return Result is
      Check : constant Result := Inputs (Effectiveness, Cr, True);
      S, U  : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      S := 1.0 + Cr;
      U := Effectiveness * S;
      return (if U >= 1.0 then Above_Largest else Value (-Ln_1p (-U) / S));
   end Parallel_Flow_Ntu;
   function Phase_Change_Ntu (Effectiveness : Real) return Result is
      Check : constant Result := Inputs (Effectiveness, 0.0, True);
   begin
      return
        (if not Check.Ok
         then Check
         elsif Effectiveness = 1.0
         then Above_Largest
         else Value (-Ln_1p (-Effectiveness)));
   end Phase_Change_Ntu;
end Ricemath_Flow_Inverse;
