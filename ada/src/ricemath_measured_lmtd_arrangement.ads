with Ricemath_Ht_Hx;
with Ricemath_Lmtd;
with Ricemath_Measured;
with Ricemath_Measured_Diff;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Plain is new Ricemath_Lmtd (Real, Types);
   with package Meas is new Ricemath_Measured (Real);
   with package Diff is new Ricemath_Measured_Diff (Real, Types, Meas);
package Ricemath_Measured_Lmtd_Arrangement with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as the plain package; one Measured per input, in plain order.
   --  The value has the bits of the plain result. Plain calls do not change.
   --  A nominal value outside the range, or a bad std_dev, is an error value.
   --  The gradient is a numeric difference of the plain function; near a limit of an input
   --  the result has the note Near_Limit.
   function Mean_Temperature_Difference
        (A : Ricemath_Ht_Hx.Arrangement;
         T_Hot_In : Measured;
         T_Hot_Out : Measured;
         T_Cold_In : Measured;
         T_Cold_Out : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Mean_Temperature_Difference
        (A : Ricemath_Ht_Hx.Arrangement;
         T_Hot_In : Measured;
         T_Hot_Out : Measured;
         T_Cold_In : Measured;
         T_Cold_Out : Measured)
         return Measured_Result;
   function Ua_From_Temperatures
        (A : Ricemath_Ht_Hx.Arrangement;
         T_Hot_In : Measured;
         T_Hot_Out : Measured;
         T_Cold_In : Measured;
         T_Cold_Out : Measured;
         Duty : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Ua_From_Temperatures
        (A : Ricemath_Ht_Hx.Arrangement;
         T_Hot_In : Measured;
         T_Hot_Out : Measured;
         T_Cold_In : Measured;
         T_Cold_Out : Measured;
         Duty : Measured)
         return Measured_Result;
   function P_And_R
        (T_In : Measured;
         T_Out : Measured;
         T_Other_In : Measured;
         T_Other_Out : Measured;
         Corr : Correlation)
         return Measured_Results;
   function P_And_R
        (T_In : Measured;
         T_Out : Measured;
         T_Other_In : Measured;
         T_Other_Out : Measured)
         return Measured_Results;
end Ricemath_Measured_Lmtd_Arrangement;
