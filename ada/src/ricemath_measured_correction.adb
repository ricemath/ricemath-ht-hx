package body Ricemath_Measured_Correction is
   use Diff;

   function Shell_Tube_Correction_Factor
        (P, R : Measured;
         Shell_Passes : Natural;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_Tube_Correction_Factor
               (X (1), X (2), Shell_Passes)));
      function Run is new Propagate
        (2, 1, "p,r", "up", Call);
   begin
      return
        Run
          ([P.Value, R.Value, others => 0.0],
           [P.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_Tube_Correction_Factor;

   function Shell_Tube_Correction_Factor
        (P, R : Measured;
         Shell_Passes : Natural)
         return Measured_Result
   is (Shell_Tube_Correction_Factor (P, R, Shell_Passes, Identity (2)));

   function Shell_Tube_Max_P
        (R : Measured;
         Shell_Passes : Natural)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_Tube_Max_P
               (X (1), Shell_Passes)));
      function Run is new Propagate
        (1, 1, "r", "p", Call);
   begin
      return
        Run
          ([R.Value, others => 0.0],
           [R.Std_Dev, others => 0.0],
           Identity (1)) (1);
   end Shell_Tube_Max_P;

   function Correction_Factor
        (A : Ricemath_Ht_Hx.Arrangement;
         P, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Correction_Factor
               (A, X (1), X (2))));
      function Run is new Propagate
        (2, 1, "p,r", "up", Call);
   begin
      return
        Run
          ([P.Value, R.Value, others => 0.0],
           [P.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Correction_Factor;

   function Correction_Factor
        (A : Ricemath_Ht_Hx.Arrangement;
         P, R : Measured)
         return Measured_Result
   is (Correction_Factor (A, P, R, Identity (2)));

   function Crossflow_Both_Mixed_Correction_Factor
        (P, R : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Crossflow_Both_Mixed_Correction_Factor
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "p,r", "up", Call);
   begin
      return
        Run
          ([P.Value, R.Value, others => 0.0],
           [P.Std_Dev, R.Std_Dev, others => 0.0],
           Corr) (1);
   end Crossflow_Both_Mixed_Correction_Factor;

   function Crossflow_Both_Mixed_Correction_Factor
        (P, R : Measured)
         return Measured_Result
   is (Crossflow_Both_Mixed_Correction_Factor (P, R, Identity (2)));

end Ricemath_Measured_Correction;
