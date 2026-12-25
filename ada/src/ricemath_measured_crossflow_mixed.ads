with Ricemath_Ht_Hx;
with Ricemath_Crossflow_Mixed;
with Ricemath_Measured;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Plain is new Ricemath_Crossflow_Mixed (Real, Types);
   with package Meas is new Ricemath_Measured (Real);
package Ricemath_Measured_Crossflow_Mixed with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as Ricemath_Crossflow_Mixed; one Measured per input in the order of the
   --  plain function. The value has the bits of the plain result. Plain calls do not change.
   --  A nominal value outside the range, or a bad std_dev, is an error value.
   --  Ntu has the range 0 to infinity; Effectiveness and Cr have the range 0 to 1;
   --  nominal +/- 2 std_dev outside a range gives Near_Limit. A slope that is not finite
   --  gives Unavailable when its input has a std_dev above 0.
   function Crossflow_Cmax_Mixed_Effectiveness
     (Ntu, Cr : Measured) return Measured_Result;
   function Crossflow_Cmax_Mixed_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result;
   function Crossflow_Cmin_Mixed_Effectiveness
     (Ntu, Cr : Measured) return Measured_Result;
   function Crossflow_Cmin_Mixed_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result;
   function Crossflow_Cmax_Mixed_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result;
   function Crossflow_Cmax_Mixed_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result;
   function Crossflow_Cmin_Mixed_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result;
   function Crossflow_Cmin_Mixed_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result;
private
   --  Checks, notes and propagation shared by the four functions. First is the first input
   --  (ntu or effectiveness) with its upper limit; the second input is cr in 0 to 1.
   function Finish
     (B        : Types.Result;
      First    : Measured;
      Cr       : Measured;
      Is_Ntu   : Boolean;
      G        : Gradient;
      Corr     : Correlation) return Measured_Result;

   function Cmax_Gradient (N, C : Real) return Gradient;
   function Cmin_Gradient (N, C : Real) return Gradient;
   function Cmax_Ntu_Gradient (E, C : Real; Ntu : Real) return Gradient;
   function Cmin_Ntu_Gradient (E, C : Real; Ntu : Real) return Gradient;

   --  x**2 / 2 + 2 c x**3 / 3 + 3 c**2 x**4 / 4, the series used for a small c x.
   function Slope_Series (X, C : Real) return Real;
end Ricemath_Measured_Crossflow_Mixed;
