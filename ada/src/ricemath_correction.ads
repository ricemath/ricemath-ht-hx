with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Correction with SPARK_Mode => Off, Pure is
   --  Floating arithmetic uses Ada elementary functions.
   subtype Result is Types.Result;
   --  Dimensionless F=S*num/den, S=sqrt(1+R*R), with the P1 of one shell.
   --  num=ln((1-P1)/(1-P1*R))/(R-1), or P1/(1-P1) at R=1.
   --  den=ln((2-P1*(R+1-S))/(2-P1*(R+1+S))); F=1 at P=0 or R=0.
   --  Invalid_Input: p, r, shell_passes in order. No_Value: physical limit or nonfinite F.
   function Shell_Tube_Correction_Factor
     (P, R : Real; Shell_Passes : Natural) return Result;
   --  Dimensionless P1=2/(1+R+sqrt(1+R*R)), combined for N shells in series.
   --  Invalid_Input: finite nonnegative r, then shell_passes>=1. No_Value: nonfinite P.
   function Shell_Tube_Max_P (R : Real; Shell_Passes : Natural) return Result;
   --  Dimensionless F=NTU_counterflow/NTU_arrangement; R>1 uses P*R and 1/R.
   --  Invalid_Input: p, r, shell_passes or both-mixed arrangement. Inverse errors propagate.
   function Correction_Factor
     (A : Ricemath_Ht_Hx.Arrangement; P, R : Real) return Result;
   --  Dimensionless F=NTU_counterflow/NTU_both_mixed; R>1 uses P*R and 1/R; F=1 at P=0.
   --  Invalid_Input: p in [0,1], then r finite and at least 0. No_Value: P*R at or above 1.
   function Crossflow_Both_Mixed_Correction_Factor (P, R : Real) return Result;
end Ricemath_Correction;
