with Ricemath_Floats;
with Ricemath_Crossflow_Mixed;

package body Ricemath_Flow is
   package Math is new Ricemath_Floats (Real);
   package Shared is new Ricemath_Crossflow_Mixed (Real, Types);
   use Math;
   use Shared;
   function Counterflow_Effectiveness (Ntu, Cr : Real) return Types.Result is
      Check : constant Types.Result := Inputs (Ntu, Cr);
      D, E  : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      D := 1.0 - Cr;
      if D = 0.0 then
         return Value (Ntu / (1.0 + Ntu));
      end if;
      E := Exp_M1 (-(Ntu * D));
      return Value (-E / (D - Cr * E));
   end Counterflow_Effectiveness;
   function Parallel_Flow_Effectiveness (Ntu, Cr : Real) return Types.Result is
      Check : constant Types.Result := Inputs (Ntu, Cr);
      S     : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      S := 1.0 + Cr;
      return Value (-Exp_M1 (-(Ntu * S)) / S);
   end Parallel_Flow_Effectiveness;
   function Phase_Change_Effectiveness (Ntu : Real) return Types.Result is
      Check : constant Types.Result := Inputs (Ntu, 0.0);
   begin
      if not Check.Ok then
         return Check;
      end if;
      return Value (-Exp_M1 (-Ntu));
   end Phase_Change_Effectiveness;
end Ricemath_Flow;
