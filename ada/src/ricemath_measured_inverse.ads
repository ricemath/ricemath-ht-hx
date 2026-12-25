with Ricemath_Ht_Hx;
with Ricemath_Flow_Inverse;
with Ricemath_Measured;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Plain is new Ricemath_Flow_Inverse (Real, Types);
   with package Meas is new Ricemath_Measured (Real);
package Ricemath_Measured_Inverse with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as Ricemath_Flow_Inverse; one Measured per input in the order of the plain
   --  function. The value has the bits of the plain result. Plain calls do not change.
   --  A nominal value outside the range, or a bad std_dev, is an error value.
   --  Both inputs have the range 0 to 1; nominal +/- 2 std_dev outside it gives Near_Limit.
   function Counterflow_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result;
   function Counterflow_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result;
   function Parallel_Flow_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result;
   function Parallel_Flow_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result;
end Ricemath_Measured_Inverse;
