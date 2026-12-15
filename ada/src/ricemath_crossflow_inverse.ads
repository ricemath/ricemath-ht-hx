with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Crossflow_Inverse with SPARK_Mode => Off, Pure is
   --  Floating arithmetic uses the exact series and a bracketed root.
   subtype Result is Types.Result;
   --  Invert the dimensionless Poisson-tail series; at cr=0: -ln(1-effectiveness).
   --  Invalid_Input: effectiveness then cr, each finite in [0,1].
   --  No_Value: e=1, e>=value at 1e6 for cr>0, or nonfinite; No_Convergence: solver limit.
   function Crossflow_Unmixed_Ntu (Effectiveness, Cr : Real) return Result;
end Ricemath_Crossflow_Inverse;
