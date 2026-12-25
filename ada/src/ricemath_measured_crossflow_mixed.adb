package body Ricemath_Measured_Crossflow_Mixed is
   use Diff;

   function Crossflow_Cmax_Mixed_Effectiveness
        (Ntu, Cr : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Crossflow_Cmax_Mixed_Effectiveness
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "ntu,cr", "pu", Call);
   begin
      return
        Run
          ([Ntu.Value, Cr.Value, others => 0.0],
           [Ntu.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Crossflow_Cmax_Mixed_Effectiveness;

   function Crossflow_Cmax_Mixed_Effectiveness
        (Ntu, Cr : Measured)
         return Measured_Result
   is (Crossflow_Cmax_Mixed_Effectiveness (Ntu, Cr, Identity (2)));

   function Crossflow_Cmin_Mixed_Effectiveness
        (Ntu, Cr : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Crossflow_Cmin_Mixed_Effectiveness
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "ntu,cr", "pu", Call);
   begin
      return
        Run
          ([Ntu.Value, Cr.Value, others => 0.0],
           [Ntu.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Crossflow_Cmin_Mixed_Effectiveness;

   function Crossflow_Cmin_Mixed_Effectiveness
        (Ntu, Cr : Measured)
         return Measured_Result
   is (Crossflow_Cmin_Mixed_Effectiveness (Ntu, Cr, Identity (2)));

   function Crossflow_Both_Mixed_Effectiveness
        (Ntu, Cr : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Crossflow_Both_Mixed_Effectiveness
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "ntu,cr", "pu", Call);
   begin
      return
        Run
          ([Ntu.Value, Cr.Value, others => 0.0],
           [Ntu.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Crossflow_Both_Mixed_Effectiveness;

   function Crossflow_Both_Mixed_Effectiveness
        (Ntu, Cr : Measured)
         return Measured_Result
   is (Crossflow_Both_Mixed_Effectiveness (Ntu, Cr, Identity (2)));

   function Crossflow_Cmax_Mixed_Ntu
        (Effectiveness, Cr : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Crossflow_Cmax_Mixed_Ntu
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "effectiveness,cr", "uu", Call);
   begin
      return
        Run
          ([Effectiveness.Value, Cr.Value, others => 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Crossflow_Cmax_Mixed_Ntu;

   function Crossflow_Cmax_Mixed_Ntu
        (Effectiveness, Cr : Measured)
         return Measured_Result
   is (Crossflow_Cmax_Mixed_Ntu (Effectiveness, Cr, Identity (2)));

   function Crossflow_Cmin_Mixed_Ntu
        (Effectiveness, Cr : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Crossflow_Cmin_Mixed_Ntu
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "effectiveness,cr", "uu", Call);
   begin
      return
        Run
          ([Effectiveness.Value, Cr.Value, others => 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Crossflow_Cmin_Mixed_Ntu;

   function Crossflow_Cmin_Mixed_Ntu
        (Effectiveness, Cr : Measured)
         return Measured_Result
   is (Crossflow_Cmin_Mixed_Ntu (Effectiveness, Cr, Identity (2)));

   function Crossflow_Both_Mixed_Ntu
        (Effectiveness, Cr : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Crossflow_Both_Mixed_Ntu
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "effectiveness,cr", "uu", Call);
   begin
      return
        Run
          ([Effectiveness.Value, Cr.Value, others => 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Crossflow_Both_Mixed_Ntu;

   function Crossflow_Both_Mixed_Ntu
        (Effectiveness, Cr : Measured)
         return Measured_Result
   is (Crossflow_Both_Mixed_Ntu (Effectiveness, Cr, Identity (2)));

   function Crossflow_Both_Mixed_Peak
        (Cr : Measured)
         return Measured_Results
   is
      function Call (X : Vec) return Outs;

      function Call (X : Vec) return Outs is
         R : constant Plain.Peak_Result :=
           Plain.Crossflow_Both_Mixed_Peak
             (X (1));
      begin
         return
           (if R.Ok
            then (Ok => True, V => [R.Ntu, R.Effectiveness, others => 0.0])
            else (Ok => False, Failure => R.Failure));
      end Call;

      function Run is new Propagate
        (1, 2, "cr", "u", Call);
   begin
      return
        Run
          ([Cr.Value, others => 0.0],
           [Cr.Std_Dev, others => 0.0],
           Identity (1));
   end Crossflow_Both_Mixed_Peak;

end Ricemath_Measured_Crossflow_Mixed;
