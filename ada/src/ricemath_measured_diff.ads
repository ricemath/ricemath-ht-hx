with Ricemath_Ht_Hx;
with Ricemath_Measured;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Meas is new Ricemath_Measured (Real);
package Ricemath_Measured_Diff with SPARK_Mode => Off, Pure is
   use Meas;
   --  Shared propagation for the Measured overloads whose gradient is a numerical derivative
   --  of the plain function (central difference of two steps, one-sided at a range end).
   --  F returns the plain result for the inputs X (1 .. N). Lo and Hi are the ranges of the
   --  inputs; nominal +/- 2 std_dev outside a range gives Near_Limit. Names is a comma list.
   --  The value has the bits of the plain result: it is F at the nominal inputs.
   function Propagate
     (F      : access function (X : Gradient) return Types.Result;
      X, U   : Gradient;
      Lo, Hi : Gradient;
      N      : Positive;
      Names  : String;
      Corr   : Correlation) return Measured_Result;
end Ricemath_Measured_Diff;
