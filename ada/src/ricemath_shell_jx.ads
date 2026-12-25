with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Shell_Jx with SPARK_Mode => Off, Pure is
   --  Floating arithmetic uses Ada elementary functions.
   subtype Result is Types.Result;
   --  Shell fluid is side 1: ntu1=UA/Cs and r=Cs/Ct, both dimensionless; p is the shell
   --  temperature change over the largest difference. P functions: Invalid_Input ntu1 then r,
   --  finite and at least 0. Ntu1 and correction functions: Invalid_Input p (finite, in [0,1])
   --  then r. No_Value: p at or above the largest P of the shell, or a nonfinite result.
   --  F shell, two tube passes: counterflow relation; the correction factor is 1.
   function Shell_F_P (Ntu1, R : Real) return Result;
   function Shell_F_Ntu1 (P, R : Real) return Result;
   function Shell_F_Correction_Factor (P, R : Real) return Result;
   --  J shell, one tube pass: mean of counterflow and parallel flow halves.
   function Shell_J_P (Ntu1, R : Real) return Result;
   function Shell_J_Ntu1 (P, R : Real) return Result;
   function Shell_J_Correction_Factor (P, R : Real) return Result;
   --  X shell: crossflow with both fluids unmixed; r above 1 is folded to 1/r.
   function Shell_X_P (Ntu1, R : Real) return Result;
   function Shell_X_Ntu1 (P, R : Real) return Result;
   function Shell_X_Correction_Factor (P, R : Real) return Result;
   --  J shell, two tube passes: matrix exponential of the two halves. Also Invalid_Input:
   --  ntu1 at most 50, and ntu1*(1+r) at most 60. No_Value: p at or above the peak P.
   function Shell_J2_P (Ntu1, R : Real) return Result;
   function Shell_J2_Ntu1 (P, R : Real) return Result;
   function Shell_J2_Correction_Factor (P, R : Real) return Result;
end Ricemath_Shell_Jx;
