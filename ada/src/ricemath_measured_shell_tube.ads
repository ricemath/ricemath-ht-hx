with Ricemath_Ht_Hx;
with Ricemath_Shell_Tube;
with Ricemath_Measured;
with Ricemath_Measured_Diff;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Plain is new Ricemath_Shell_Tube (Real, Types);
   with package Meas is new Ricemath_Measured (Real);
   with package Diff is new Ricemath_Measured_Diff (Real, Types, Meas);
package Ricemath_Measured_Shell_Tube with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as the plain package; one Measured per input, in plain order.
   --  The value has the bits of the plain result. Plain calls do not change.
   --  A nominal value outside the range, or a bad std_dev, is an error value.
   --  The gradient is a numeric difference of the plain function; near a limit of an input
   --  the result has the note Near_Limit.
   function Shell_Tube_Effectiveness
        (Ntu, Cr : Measured;
         Shell_Passes : Plain.Count;
         Corr : Correlation)
         return Measured_Result;
   function Shell_Tube_Effectiveness
        (Ntu, Cr : Measured;
         Shell_Passes : Plain.Count)
         return Measured_Result;
   function Shell_Tube_Ntu
        (Effectiveness, Cr : Measured;
         Shell_Passes : Plain.Count;
         Corr : Correlation)
         return Measured_Result;
   function Shell_Tube_Ntu
        (Effectiveness, Cr : Measured;
         Shell_Passes : Plain.Count)
         return Measured_Result;
   function Series_Counterflow_Effectiveness
        (Unit_Effectiveness, Cr : Measured;
         Units : Plain.Count;
         Corr : Correlation)
         return Measured_Result;
   function Series_Counterflow_Effectiveness
        (Unit_Effectiveness, Cr : Measured;
         Units : Plain.Count)
         return Measured_Result;
   function Series_Counterflow_Unit_Effectiveness
        (Effectiveness, Cr : Measured;
         Units : Plain.Count;
         Corr : Correlation)
         return Measured_Result;
   function Series_Counterflow_Unit_Effectiveness
        (Effectiveness, Cr : Measured;
         Units : Plain.Count)
         return Measured_Result;
   function Series_Parallel_Effectiveness
        (Unit_Effectiveness, Cr : Measured;
         Units : Plain.Count;
         Corr : Correlation)
         return Measured_Result;
   function Series_Parallel_Effectiveness
        (Unit_Effectiveness, Cr : Measured;
         Units : Plain.Count)
         return Measured_Result;
   function Series_Parallel_Unit_Effectiveness
        (Effectiveness, Cr : Measured;
         Units : Plain.Count;
         Corr : Correlation)
         return Measured_Result;
   function Series_Parallel_Unit_Effectiveness
        (Effectiveness, Cr : Measured;
         Units : Plain.Count)
         return Measured_Result;
end Ricemath_Measured_Shell_Tube;
