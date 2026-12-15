with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Crossflow_Unmixed with SPARK_Mode => Off, Pure is
   --  Floating arithmetic uses binary64 Poisson sums and Ada elementary functions.
   subtype Result is Types.Result;
   --  sum(P(n+1,ntu)*P(n+1,cr*ntu))/(cr*ntu); P is a Poisson upper tail.
   --  Inputs and effectiveness have no unit. Zero NTU gives zero.
   --  Cr below epsilon gives 1-exp(-ntu). Invalid_Input: ntu finite in [0,1e6],
   --  then cr finite in [0,1]. No_Value: nonfinite result.
   function Crossflow_Unmixed_Effectiveness (Ntu, Cr : Real) return Result;
   --  1-exp((ntu**0.22/cr)*(exp(-cr*ntu**0.78)-1)); cr=0 gives 1-exp(-ntu).
   --  Inputs and result have no unit. Invalid_Input: ntu finite and nonnegative,
   --  then cr finite in [0,1]. No_Value: nonfinite result. There is no NTU cap.
   function Crossflow_Unmixed_Effectiveness_Approx
     (Ntu, Cr : Real) return Result;
end Ricemath_Crossflow_Unmixed;
