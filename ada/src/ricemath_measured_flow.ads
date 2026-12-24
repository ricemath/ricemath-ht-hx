with Ricemath_Ht_Hx;
with Ricemath_Flow;
with Ricemath_Measured;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Plain is new Ricemath_Flow (Real, Types);
   with package Meas is new Ricemath_Measured (Real, Types);
package Ricemath_Measured_Flow with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as Ricemath_Flow; one Measured per input in the order of the plain function.
   --  The value has the bits of the plain result. Plain calls do not change.
   --  A nominal value outside the range, or a bad std_dev, is an error value.
   --  Near an input limit the result has the note Near_Limit. At cr = 1 (a seam) the note
   --  Near_Limit holds a corner; a jump is an error value.
   function Counterflow_Effectiveness (Ntu, Cr : Measured) return Measured_Result;
   function Counterflow_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result;
   function Parallel_Flow_Effectiveness (Ntu, Cr : Measured) return Measured_Result;
   function Parallel_Flow_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result;
   function Phase_Change_Effectiveness (Ntu : Measured) return Measured_Result;
end Ricemath_Measured_Flow;
