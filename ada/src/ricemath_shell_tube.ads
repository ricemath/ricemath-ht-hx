with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Shell_Tube with SPARK_Mode => Off, Pure is
   --  Floating arithmetic uses Ada elementary functions.
   subtype Result is Types.Result;
   type Count is range 0 .. 2**32 - 1;
   --  All inputs and outputs are dimensionless; NTU is total UA/Cmin.
   --  e1=2/(1+cr+s*coth(ntu*s/(2*N))), s=sqrt(1+cr*cr).
   --  Combine shells by (rho**N-1)/(rho**N-cr), rho=(1-e1*cr)/(1-e1).
   --  Invalid_Input: ntu finite nonnegative, cr finite in [0,1], shell_passes>=1,
   --  in that order. No_Value: nonfinite result.
   function Shell_Tube_Effectiveness
     (Ntu, Cr : Real; Shell_Passes : Count) return Result;
   --  Recover e1 from the series; q=(2/e1-(1+cr))/sqrt(1+cr*cr).
   --  NTU=N*ln(1+2/(q-1))/sqrt(1+cr*cr). Inputs and output have no unit.
   --  Invalid_Input: effectiveness, cr finite in [0,1], then shell_passes>=1.
   --  No_Value: effectiveness at/above the arrangement limit or nonfinite result.
   function Shell_Tube_Ntu
     (Effectiveness, Cr : Real; Shell_Passes : Count) return Result;
   --  Dimensionless series: 1/(1+d/expm1(N*ln1p(w*d))), w=e/(1-e), d=1-cr.
   --  At cr=1: N*w/(N*w+1). Zero and one are accepted limits.
   --  Invalid_Input: unit_effectiveness, cr finite in [0,1], then units>=1.
   --  No_Value: nonfinite result.
   function Series_Counterflow_Effectiveness
     (Unit_Effectiveness, Cr : Real; Units : Count) return Result;
   --  Dimensionless inverse: h/(h+d), h=expm1(ln1p(e*d/(1-e))/N), d=1-cr.
   --  At cr=1: e/(N-(N-1)*e). Zero and one are accepted limits.
   --  Invalid_Input: effectiveness, cr finite in [0,1], then units>=1.
   --  No_Value: nonfinite result.
   function Series_Counterflow_Unit_Effectiveness
     (Effectiveness, Cr : Real; Units : Count) return Result;
   --  Dimensionless parallel series: -expm1(N*ln1p(-e*(1+cr)))/(1+cr).
   --  Invalid_Input: unit_effectiveness, cr finite in [0,1], then units>=1.
   --  No_Value: e>=1/(1+cr) or nonfinite result.
   function Series_Parallel_Effectiveness
     (Unit_Effectiveness, Cr : Real; Units : Count) return Result;
   --  Dimensionless inverse: -expm1(ln1p(-e*(1+cr))/N)/(1+cr).
   --  Invalid_Input: effectiveness, cr finite in [0,1], then units>=1.
   --  No_Value: e>=1/(1+cr) or nonfinite result.
   function Series_Parallel_Unit_Effectiveness
     (Effectiveness, Cr : Real; Units : Count) return Result;
end Ricemath_Shell_Tube;
