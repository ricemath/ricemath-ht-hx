with Ricemath_Ht_Hx;
with Ricemath_Crossflow_Unmixed;
with Ricemath_Crossflow_Mixed;
with Ricemath_Crossflow_Inverse;
with Ricemath_Measured;
with Ricemath_Measured_Diff;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Unmixed is new Ricemath_Crossflow_Unmixed (Real, Types);
   with package Mixed is new Ricemath_Crossflow_Mixed (Real, Types);
   with package Inverse is new Ricemath_Crossflow_Inverse (Real, Types);
   with package Meas is new Ricemath_Measured (Real);
   with package Diff is new Ricemath_Measured_Diff (Real, Types, Meas);
package Ricemath_Measured_Crossflow_Exact with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as the plain packages; one Measured per input in the order of the plain
   --  function. The value has the bits of the plain result; the gradient is a numerical
   --  derivative. Ntu has the range 0 to infinity, Cr and Effectiveness 0 to 1.
   function Crossflow_Unmixed_Effectiveness
     (Ntu, Cr : Measured) return Measured_Result;
   function Crossflow_Unmixed_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result;
   function Crossflow_Unmixed_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result;
   function Crossflow_Unmixed_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result;
   function Crossflow_Both_Mixed_Effectiveness
     (Ntu, Cr : Measured) return Measured_Result;
   function Crossflow_Both_Mixed_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result;
   function Crossflow_Both_Mixed_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result;
   function Crossflow_Both_Mixed_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result;
end Ricemath_Measured_Crossflow_Exact;
