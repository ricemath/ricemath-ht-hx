package body Ricemath_Measured_Shell_Jx is
   use Diff;

   function Shell_F_P
        (Ntu1, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_F_P
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "ntu1,r", "pp", Call);
   begin
      return
        Run
          ([Ntu1.Value, R.Value, others => 0.0],
           [Ntu1.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_F_P;

   function Shell_F_P
        (Ntu1, R : Measured)
         return Measured_Result
   is (Shell_F_P (Ntu1, R, Identity (2)));

   function Shell_F_Ntu1
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_F_Ntu1
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "p,r", "up", Call);
   begin
      return
        Run
          ([P.Value, R.Value, others => 0.0],
           [P.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_F_Ntu1;

   function Shell_F_Ntu1
        (P, R : Measured)
         return Measured_Result
   is (Shell_F_Ntu1 (P, R, Identity (2)));

   function Shell_F_Correction_Factor
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_F_Correction_Factor
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "p,r", "up", Call);
   begin
      return
        Run
          ([P.Value, R.Value, others => 0.0],
           [P.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_F_Correction_Factor;

   function Shell_F_Correction_Factor
        (P, R : Measured)
         return Measured_Result
   is (Shell_F_Correction_Factor (P, R, Identity (2)));

   function Shell_J_P
        (Ntu1, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_J_P
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "ntu1,r", "pp", Call);
   begin
      return
        Run
          ([Ntu1.Value, R.Value, others => 0.0],
           [Ntu1.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_J_P;

   function Shell_J_P
        (Ntu1, R : Measured)
         return Measured_Result
   is (Shell_J_P (Ntu1, R, Identity (2)));

   function Shell_J_Ntu1
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_J_Ntu1
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "p,r", "up", Call);
   begin
      return
        Run
          ([P.Value, R.Value, others => 0.0],
           [P.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_J_Ntu1;

   function Shell_J_Ntu1
        (P, R : Measured)
         return Measured_Result
   is (Shell_J_Ntu1 (P, R, Identity (2)));

   function Shell_J_Correction_Factor
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_J_Correction_Factor
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "p,r", "up", Call);
   begin
      return
        Run
          ([P.Value, R.Value, others => 0.0],
           [P.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_J_Correction_Factor;

   function Shell_J_Correction_Factor
        (P, R : Measured)
         return Measured_Result
   is (Shell_J_Correction_Factor (P, R, Identity (2)));

   function Shell_X_P
        (Ntu1, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_X_P
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "ntu1,r", "pp", Call);
   begin
      return
        Run
          ([Ntu1.Value, R.Value, others => 0.0],
           [Ntu1.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_X_P;

   function Shell_X_P
        (Ntu1, R : Measured)
         return Measured_Result
   is (Shell_X_P (Ntu1, R, Identity (2)));

   function Shell_X_Ntu1
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_X_Ntu1
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "p,r", "up", Call);
   begin
      return
        Run
          ([P.Value, R.Value, others => 0.0],
           [P.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_X_Ntu1;

   function Shell_X_Ntu1
        (P, R : Measured)
         return Measured_Result
   is (Shell_X_Ntu1 (P, R, Identity (2)));

   function Shell_X_Correction_Factor
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_X_Correction_Factor
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "p,r", "up", Call);
   begin
      return
        Run
          ([P.Value, R.Value, others => 0.0],
           [P.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_X_Correction_Factor;

   function Shell_X_Correction_Factor
        (P, R : Measured)
         return Measured_Result
   is (Shell_X_Correction_Factor (P, R, Identity (2)));

   function Shell_J2_P
        (Ntu1, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_J2_P
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "ntu1,r", "pp", Call);
   begin
      return
        Run
          ([Ntu1.Value, R.Value, others => 0.0],
           [Ntu1.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_J2_P;

   function Shell_J2_P
        (Ntu1, R : Measured)
         return Measured_Result
   is (Shell_J2_P (Ntu1, R, Identity (2)));

   function Shell_J2_Ntu1
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_J2_Ntu1
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "p,r", "up", Call);
   begin
      return
        Run
          ([P.Value, R.Value, others => 0.0],
           [P.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_J2_Ntu1;

   function Shell_J2_Ntu1
        (P, R : Measured)
         return Measured_Result
   is (Shell_J2_Ntu1 (P, R, Identity (2)));

   function Shell_J2_Correction_Factor
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_J2_Correction_Factor
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "p,r", "up", Call);
   begin
      return
        Run
          ([P.Value, R.Value, others => 0.0],
           [P.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_J2_Correction_Factor;

   function Shell_J2_Correction_Factor
        (P, R : Measured)
         return Measured_Result
   is (Shell_J2_Correction_Factor (P, R, Identity (2)));

end Ricemath_Measured_Shell_Jx;
