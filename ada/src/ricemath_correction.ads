with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Correction with SPARK_Mode => Off, Pure is
   --  Floating arithmetic uses Ada elementary functions.
   subtype Result is Types.Result;
   --  Dimensionless F = S*num/den at the P of one shell; S=sqrt(1+R*R).
   --  num=ln((1-P1)/(1-P1*R))/(R-1), den=ln((2-P1*(R+1-S))/(2-P1*(R+1+S))).
   --  At R=1, num=P1/(1-P1). At P=0 or R=0, F=1.
   --  Invalid_Input checks p, r, shell_passes in order. No_Value: P reaches its
   --  physical limit, or the result is nonfinite. Inputs and result have no unit.
   function Shell_Tube_Correction_Factor
     (P, R : Real; Shell_Passes : Natural) return Result;
   --  P1=2/(1+R+sqrt(1+R*R)), combined for N shells in counterflow series.
   --  Dimensionless. Invalid_Input checks finite nonnegative r, then shell_passes>=1.
   --  No_Value: a nonfinite result.
   function Shell_Tube_Max_P (R : Real; Shell_Passes : Natural) return Result;
   --  Dimensionless F=NTU_counterflow/NTU_arrangement; R>1 uses P*R and 1/R.
   --  Counterflow gives 1; shell-and-tube uses the function above.
   --  Invalid_Input: p then r, shell_passes, or unsupported both-mixed arrangement.
   --  No_Value and No_Convergence propagate from inverse functions and finite checks.
   function Correction_Factor
     (A : Ricemath_Ht_Hx.Arrangement; P, R : Real) return Result;
end Ricemath_Correction;
