package body Ricemath_Measured_Correction is
   function Shell_Tube_Correction_Factor
     (P, R : Measured; Shell_Passes : Natural; Corr : Correlation) return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Plain.Shell_Tube_Correction_Factor (X (1), X (2), Shell_Passes));
   begin
      return
        Diff.Propagate
          (F'Access, [P.Value, R.Value, 0.0, 0.0], [P.Std_Dev, R.Std_Dev, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0], [1.0, Real'Last, 0.0, 0.0], 2, "P,R", Corr);
   end Shell_Tube_Correction_Factor;

   function Shell_Tube_Correction_Factor
     (P, R : Measured; Shell_Passes : Natural) return Measured_Result
   is (Shell_Tube_Correction_Factor (P, R, Shell_Passes, Identity (2)));

   function Shell_Tube_Max_P
     (R : Measured; Shell_Passes : Natural; Corr : Correlation) return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Plain.Shell_Tube_Max_P (X (1), Shell_Passes));
   begin
      return
        Diff.Propagate
          (F'Access, [R.Value, 0.0, 0.0, 0.0], [R.Std_Dev, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0], [Real'Last, 0.0, 0.0, 0.0], 1, "R", Corr);
   end Shell_Tube_Max_P;

   function Shell_Tube_Max_P
     (R : Measured; Shell_Passes : Natural) return Measured_Result
   is (Shell_Tube_Max_P (R, Shell_Passes, Identity (1)));

end Ricemath_Measured_Correction;
