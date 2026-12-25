package body Ricemath_Measured_Crossflow_Unmixed is
   use Diff;

   function Crossflow_Unmixed_Effectiveness
        (Ntu, Cr : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Crossflow_Unmixed_Effectiveness
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "ntu,cr", "pu", Call);
   begin
      return
        Run
          ([Ntu.Value, Cr.Value, others => 0.0],
           [Ntu.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Crossflow_Unmixed_Effectiveness;

   function Crossflow_Unmixed_Effectiveness
        (Ntu, Cr : Measured)
         return Measured_Result
   is (Crossflow_Unmixed_Effectiveness (Ntu, Cr, Identity (2)));

   function Crossflow_Unmixed_Effectiveness_Approx
        (Ntu, Cr : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Crossflow_Unmixed_Effectiveness_Approx
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "ntu,cr", "pu", Call);
   begin
      return
        Run
          ([Ntu.Value, Cr.Value, others => 0.0],
           [Ntu.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Crossflow_Unmixed_Effectiveness_Approx;

   function Crossflow_Unmixed_Effectiveness_Approx
        (Ntu, Cr : Measured)
         return Measured_Result
   is (Crossflow_Unmixed_Effectiveness_Approx (Ntu, Cr, Identity (2)));

end Ricemath_Measured_Crossflow_Unmixed;
