with Ricemath_Ht_Hx;
with Ricemath_Lmtd;
with Ricemath_Measured;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Plain is new Ricemath_Lmtd (Real, Types);
   with package Meas is new Ricemath_Measured (Real);
package Ricemath_Measured_Lmtd with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as Ricemath_Lmtd; one Measured per input in the order of the plain function.
   --  The value has the bits of the plain result. Plain calls do not change.
   --  A nominal value outside the range, or a bad std_dev, is an error value.
   --  The ends of the log mean must stay positive: nominal - 2 std_dev <= 0 gives Near_Limit.
   function Log_Mean_Temperature_Difference
     (Dt_A, Dt_B : Measured) return Measured_Result;
   function Log_Mean_Temperature_Difference
     (Dt_A, Dt_B : Measured; Corr : Correlation) return Measured_Result;
   function Counterflow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured)
      return Measured_Result;
   function Counterflow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured;
      Corr                                       : Correlation)
      return Measured_Result;
   function Parallel_Flow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured)
      return Measured_Result;
   function Parallel_Flow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured;
      Corr                                       : Correlation)
      return Measured_Result;
private
   function Name (I : Positive; N : Positive) return String;

   --  Partial derivatives of the log mean L (a, b) with respect to a and b.
   function Partials (A, B, L : Real) return Gradient;

   function Finish
     (B     : Types.Result;
      A, Bb : Measured;
      G     : Gradient;
      U     : Gradient;
      N     : Positive;
      Corr  : Correlation) return Measured_Result;
end Ricemath_Measured_Lmtd;
