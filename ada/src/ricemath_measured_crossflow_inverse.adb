package body Ricemath_Measured_Crossflow_Inverse is
   use Diff;

   function Crossflow_Unmixed_Ntu
        (Effectiveness, Cr : Measured;
         Corr : Correlation)
         return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Crossflow_Unmixed_Ntu
               (X (1), X (2))));
      function Run is new Propagate
        (2, 1, "effectiveness,cr", "uu", Call);
   begin
      return
        Run
          ([Effectiveness.Value, Cr.Value, others => 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Crossflow_Unmixed_Ntu;

   function Crossflow_Unmixed_Ntu
        (Effectiveness, Cr : Measured)
         return Measured_Result
   is (Crossflow_Unmixed_Ntu (Effectiveness, Cr, Identity (2)));

end Ricemath_Measured_Crossflow_Inverse;
