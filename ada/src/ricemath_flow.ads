with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Flow with SPARK_Mode => Off, Pure is
   --  Float arithmetic uses Ada elementary functions. All quantities have no unit.
   --  Each function reports No_Value for a nonfinite result.
   --  (1-exp(-ntu*(1-cr)))/(1-cr*exp(-ntu*(1-cr))); ntu/(1+ntu) at cr=1.
   --  Invalid_Input: ntu finite nonnegative, then cr finite in [0,1].
   function Counterflow_Effectiveness (Ntu, Cr : Real) return Types.Result;
   --  (1-exp(-ntu*(1+cr)))/(1+cr). Same errors and units as counterflow.
   function Parallel_Flow_Effectiveness (Ntu, Cr : Real) return Types.Result;
   --  1-exp(-ntu). Invalid_Input: ntu finite and nonnegative.
   function Phase_Change_Effectiveness (Ntu : Real) return Types.Result;
end Ricemath_Flow;
