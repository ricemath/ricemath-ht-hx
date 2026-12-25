with Ricemath_Ht_Hx;
with Ricemath_Shell_Jx;
with Ricemath_Measured;
with Ricemath_Measured_Diff;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Plain is new Ricemath_Shell_Jx (Real, Types);
   with package Meas is new Ricemath_Measured (Real);
   with package Diff is new Ricemath_Measured_Diff (Real, Types, Meas);
package Ricemath_Measured_Shell_Jx with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as the plain package; one Measured per input, in plain order.
   --  The value has the bits of the plain result. Plain calls do not change.
   --  A nominal value outside the range, or a bad std_dev, is an error value.
   --  The gradient is a numeric difference of the plain function; near a limit of an input
   --  the result has the note Near_Limit.
   function Shell_F_P
        (Ntu1, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_F_P
        (Ntu1, R : Measured)
         return Measured_Result;
   function Shell_F_Ntu1
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_F_Ntu1
        (P, R : Measured)
         return Measured_Result;
   function Shell_F_Correction_Factor
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_F_Correction_Factor
        (P, R : Measured)
         return Measured_Result;
   function Shell_J_P
        (Ntu1, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_J_P
        (Ntu1, R : Measured)
         return Measured_Result;
   function Shell_J_Ntu1
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_J_Ntu1
        (P, R : Measured)
         return Measured_Result;
   function Shell_J_Correction_Factor
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_J_Correction_Factor
        (P, R : Measured)
         return Measured_Result;
   function Shell_X_P
        (Ntu1, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_X_P
        (Ntu1, R : Measured)
         return Measured_Result;
   function Shell_X_Ntu1
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_X_Ntu1
        (P, R : Measured)
         return Measured_Result;
   function Shell_X_Correction_Factor
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_X_Correction_Factor
        (P, R : Measured)
         return Measured_Result;
   function Shell_J2_P
        (Ntu1, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_J2_P
        (Ntu1, R : Measured)
         return Measured_Result;
   function Shell_J2_Ntu1
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_J2_Ntu1
        (P, R : Measured)
         return Measured_Result;
   function Shell_J2_Correction_Factor
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result;
   function Shell_J2_Correction_Factor
        (P, R : Measured)
         return Measured_Result;
end Ricemath_Measured_Shell_Jx;
