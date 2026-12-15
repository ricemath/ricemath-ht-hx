with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Flow_Inverse with SPARK_Mode => Off, Pure is
   --  Floating arithmetic uses Ada elementary functions.
   subtype Result is Types.Result;
   --  ln(1+w*d)/d, or w at d=0; w=e/(1-e), d=1-cr. All values have no unit.
   --  Invalid_Input: e then cr finite in [0,1]. No_Value: e=1 or nonfinite result.
   function Counterflow_Ntu (Effectiveness, Cr : Real) return Result;
   --  -ln(1-e*(1+cr))/(1+cr). Inputs and NTU have no unit.
   --  Invalid_Input: e then cr finite in [0,1]. No_Value: e*(1+cr)>=1 or nonfinite.
   function Parallel_Flow_Ntu (Effectiveness, Cr : Real) return Result;
   --  -ln(1-e), dimensionless. Invalid_Input: e finite in [0,1].
   --  No_Value: e=1 or nonfinite result.
   function Phase_Change_Ntu (Effectiveness : Real) return Result;
end Ricemath_Flow_Inverse;
