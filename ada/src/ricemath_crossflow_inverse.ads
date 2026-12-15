with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Crossflow_Inverse with SPARK_Mode => Off, Pure is
   --  Floating arithmetic uses the exact series and a bracketed root.
   subtype Result is Types.Result;
   --  Solve sum(P(n+1,ntu)*P(n+1,cr*ntu))/(cr*ntu)=effectiveness.
   --  At cr=0 return -ln(1-effectiveness). Inputs and NTU have no unit.
   --  Invalid_Input: effectiveness then cr finite in [0,1]. No_Value: target=1,
   --  target at/above the forward value at 1e6, or nonfinite result.
   --  No_Convergence: the Illinois/bisection solver reaches its step limit.
   function Crossflow_Unmixed_Ntu (Effectiveness, Cr : Real) return Result;
end Ricemath_Crossflow_Inverse;
