with Ricemath_Ht_Hx;
with Ricemath_Crossflow_Mixed;
with Ricemath_Measured;
with Ricemath_Measured_Diff;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Plain is new Ricemath_Crossflow_Mixed (Real, Types);
   with package Meas is new Ricemath_Measured (Real);
   with package Diff is new Ricemath_Measured_Diff (Real, Types, Meas);
package Ricemath_Measured_Crossflow_Mixed with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as the plain package; one Measured per input, in plain order.
   --  The value has the bits of the plain result. Plain calls do not change.
   --  A nominal value outside the range, or a bad std_dev, is an error value.
   --  The gradient is a numeric difference of the plain function; near a limit of an input
   --  the result has the note Near_Limit.
   function Crossflow_Cmax_Mixed_Effectiveness
        (Ntu, Cr : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Crossflow_Cmax_Mixed_Effectiveness
        (Ntu, Cr : Measured)
         return Measured_Result;
   function Crossflow_Cmin_Mixed_Effectiveness
        (Ntu, Cr : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Crossflow_Cmin_Mixed_Effectiveness
        (Ntu, Cr : Measured)
         return Measured_Result;
   function Crossflow_Both_Mixed_Effectiveness
        (Ntu, Cr : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Crossflow_Both_Mixed_Effectiveness
        (Ntu, Cr : Measured)
         return Measured_Result;
   function Crossflow_Cmax_Mixed_Ntu
        (Effectiveness, Cr : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Crossflow_Cmax_Mixed_Ntu
        (Effectiveness, Cr : Measured)
         return Measured_Result;
   function Crossflow_Cmin_Mixed_Ntu
        (Effectiveness, Cr : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Crossflow_Cmin_Mixed_Ntu
        (Effectiveness, Cr : Measured)
         return Measured_Result;
   function Crossflow_Both_Mixed_Ntu
        (Effectiveness, Cr : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Crossflow_Both_Mixed_Ntu
        (Effectiveness, Cr : Measured)
         return Measured_Result;
   function Crossflow_Both_Mixed_Peak
        (Cr : Measured)
         return Measured_Results;
end Ricemath_Measured_Crossflow_Mixed;
