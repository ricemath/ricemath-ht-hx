package body Ricemath_Measured_Shell_Tube is
   use Diff;

   function Shell_Tube_Effectiveness
        (Ntu, Cr : Measured;
         Shell_Passes : Plain.Count;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_Tube_Effectiveness
               (X (1), X (2), Shell_Passes)));
      function Run is new Propagate
        (2, 1, "ntu,cr", "pu", Call);
   begin
      return
        Run
          ([Ntu.Value, Cr.Value, others => 0.0],
           [Ntu.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_Tube_Effectiveness;

   function Shell_Tube_Effectiveness
        (Ntu, Cr : Measured;
         Shell_Passes : Plain.Count)
         return Measured_Result
   is (Shell_Tube_Effectiveness (Ntu, Cr, Shell_Passes, Identity (2)));

   function Shell_Tube_Ntu
        (Effectiveness, Cr : Measured;
         Shell_Passes : Plain.Count;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Shell_Tube_Ntu
               (X (1), X (2), Shell_Passes)));
      function Run is new Propagate
        (2, 1, "effectiveness,cr", "uu", Call);
   begin
      return
        Run
          ([Effectiveness.Value, Cr.Value, others => 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Shell_Tube_Ntu;

   function Shell_Tube_Ntu
        (Effectiveness, Cr : Measured;
         Shell_Passes : Plain.Count)
         return Measured_Result
   is (Shell_Tube_Ntu (Effectiveness, Cr, Shell_Passes, Identity (2)));

   function Series_Counterflow_Effectiveness
        (Unit_Effectiveness, Cr : Measured;
         Units : Plain.Count;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Series_Counterflow_Effectiveness
               (X (1), X (2), Units)));
      function Run is new Propagate
        (2, 1, "unit_effectiveness,cr", "uu", Call);
   begin
      return
        Run
          ([Unit_Effectiveness.Value, Cr.Value, others => 0.0],
           [Unit_Effectiveness.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Series_Counterflow_Effectiveness;

   function Series_Counterflow_Effectiveness
        (Unit_Effectiveness, Cr : Measured;
         Units : Plain.Count)
         return Measured_Result
   is (Series_Counterflow_Effectiveness (Unit_Effectiveness, Cr, Units, Identity (2)));

   function Series_Counterflow_Unit_Effectiveness
        (Effectiveness, Cr : Measured;
         Units : Plain.Count;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Series_Counterflow_Unit_Effectiveness
               (X (1), X (2), Units)));
      function Run is new Propagate
        (2, 1, "effectiveness,cr", "uu", Call);
   begin
      return
        Run
          ([Effectiveness.Value, Cr.Value, others => 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Series_Counterflow_Unit_Effectiveness;

   function Series_Counterflow_Unit_Effectiveness
        (Effectiveness, Cr : Measured;
         Units : Plain.Count)
         return Measured_Result
   is (Series_Counterflow_Unit_Effectiveness (Effectiveness, Cr, Units, Identity (2)));

   function Series_Parallel_Effectiveness
        (Unit_Effectiveness, Cr : Measured;
         Units : Plain.Count;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Series_Parallel_Effectiveness
               (X (1), X (2), Units)));
      function Run is new Propagate
        (2, 1, "unit_effectiveness,cr", "uu", Call);
   begin
      return
        Run
          ([Unit_Effectiveness.Value, Cr.Value, others => 0.0],
           [Unit_Effectiveness.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Series_Parallel_Effectiveness;

   function Series_Parallel_Effectiveness
        (Unit_Effectiveness, Cr : Measured;
         Units : Plain.Count)
         return Measured_Result
   is (Series_Parallel_Effectiveness (Unit_Effectiveness, Cr, Units, Identity (2)));

   function Series_Parallel_Unit_Effectiveness
        (Effectiveness, Cr : Measured;
         Units : Plain.Count;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Series_Parallel_Unit_Effectiveness
               (X (1), X (2), Units)));
      function Run is new Propagate
        (2, 1, "effectiveness,cr", "uu", Call);
   begin
      return
        Run
          ([Effectiveness.Value, Cr.Value, others => 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Series_Parallel_Unit_Effectiveness;

   function Series_Parallel_Unit_Effectiveness
        (Effectiveness, Cr : Measured;
         Units : Plain.Count)
         return Measured_Result
   is (Series_Parallel_Unit_Effectiveness (Effectiveness, Cr, Units, Identity (2)));

end Ricemath_Measured_Shell_Tube;
