with Ricemath_Ht_Hx;
with Ricemath_Measured;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Meas is new Ricemath_Measured (Real);
package Ricemath_Measured_Diff with SPARK_Mode => Off, Pure is
   use Meas;
   --  Propagation for a plain function with a numeric derivative. The nominal value is the
   --  bits of the plain result. The gradient is a five-point difference of the plain function
   --  (centered, else one-sided at the edge of the domain of the inputs).
   subtype Vec is Gradient;

   --  The outputs of a plain function, or its error.
   type Outs (Ok : Boolean := False) is record
      case Ok is
         when True =>
            V : Vec := [others => 0.0];

         when False =>
            Failure : Ricemath_Ht_Hx.Error;
      end case;
   end record;

   function Lift (R : Types.Result) return Outs;

   --  N inputs, M outputs. Names: input names, comma separated, for the error texts.
   --  Kinds: one letter for each input: 'p' at least 0, 'u' from 0 to 1, 'x' no limit.
   --  The result for each output; an error gives the same error for each output.
   generic
      N     : Positive;
      M     : Positive;
      Names : String;
      Kinds : String;
      with function F (X : Vec) return Outs;
   function Propagate
     (X, U : Vec; Corr : Correlation) return Measured_Results;
end Ricemath_Measured_Diff;
