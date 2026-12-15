with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Crossflow_Inverse with SPARK_Mode => Off, Pure is
   --  Floating arithmetic uses the exact series and a bracketed root.
   subtype Result is Types.Result;
   --  Solve sum(P(n+1,ntu)*P(n+1,cr*ntu))/(cr*ntu)=effectiveness.
   --  At cr=0: -ln(1-effectiveness). All values have no unit.
   --  Invalid_Input: effectiveness then cr, each finite in [0,1].
   --  No_Value: effectiveness=1, or target>=value at 1e6 for positive cr,
   --  or a nonfinite result.
   --  No_Convergence: the Illinois/bisection solver reaches its step limit.
   function Crossflow_Unmixed_Ntu (Effectiveness, Cr : Real) return Result;
end Ricemath_Crossflow_Inverse;
