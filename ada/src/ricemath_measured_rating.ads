with Ricemath_Ht_Hx;
with Ricemath_Rating;
with Ricemath_Measured;
with Ricemath_Measured_Diff;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Plain is new Ricemath_Rating (Real, Types);
   with package Meas is new Ricemath_Measured (Real);
   with package Diff is new Ricemath_Measured_Diff (Real, Types, Meas);
package Ricemath_Measured_Rating with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as the plain package; one Measured per input, in plain order.
   --  The value has the bits of the plain result. Plain calls do not change.
   --  A nominal value outside the range, or a bad std_dev, is an error value.
   --  The gradient is a numeric difference of the plain function; near a limit of an input
   --  the result has the note Near_Limit.
   function Effectiveness
        (Layout : Ricemath_Ht_Hx.Arrangement;
         Ntu, Cr : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Effectiveness
        (Layout : Ricemath_Ht_Hx.Arrangement;
         Ntu, Cr : Measured)
         return Measured_Result;
   function Ntu
        (Layout : Ricemath_Ht_Hx.Arrangement;
         Effectiveness, Cr : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Ntu
        (Layout : Ricemath_Ht_Hx.Arrangement;
         Effectiveness, Cr : Measured)
         return Measured_Result;
   function Size_Ua
        (Layout : Ricemath_Ht_Hx.Arrangement;
         T_Hot_In : Measured;
         T_Cold_In : Measured;
         C_Hot : Measured;
         C_Cold : Measured;
         Duty : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Size_Ua
        (Layout : Ricemath_Ht_Hx.Arrangement;
         T_Hot_In : Measured;
         T_Cold_In : Measured;
         C_Hot : Measured;
         C_Cold : Measured;
         Duty : Measured)
         return Measured_Result;
   function Rate
        (Layout : Ricemath_Ht_Hx.Arrangement;
         T_Hot_In : Measured;
         T_Cold_In : Measured;
         C_Hot : Measured;
         C_Cold : Measured;
         Ua : Measured;
         Corr : Correlation)
         return Measured_Results;
   function Rate
        (Layout : Ricemath_Ht_Hx.Arrangement;
         T_Hot_In : Measured;
         T_Cold_In : Measured;
         C_Hot : Measured;
         C_Cold : Measured;
         Ua : Measured)
         return Measured_Results;
   function Counterflow_Temperatures_At
        (T_Hot_In : Measured;
         T_Cold_In : Measured;
         C_Hot : Measured;
         C_Cold : Measured;
         Ua : Measured;
         Z : Measured;
         Corr : Correlation)
         return Measured_Results;
   function Counterflow_Temperatures_At
        (T_Hot_In : Measured;
         T_Cold_In : Measured;
         C_Hot : Measured;
         C_Cold : Measured;
         Ua : Measured;
         Z : Measured)
         return Measured_Results;
   function Parallel_Flow_Temperatures_At
        (T_Hot_In : Measured;
         T_Cold_In : Measured;
         C_Hot : Measured;
         C_Cold : Measured;
         Ua : Measured;
         Z : Measured;
         Corr : Correlation)
         return Measured_Results;
   function Parallel_Flow_Temperatures_At
        (T_Hot_In : Measured;
         T_Cold_In : Measured;
         C_Hot : Measured;
         C_Cold : Measured;
         Ua : Measured;
         Z : Measured)
         return Measured_Results;
end Ricemath_Measured_Rating;
