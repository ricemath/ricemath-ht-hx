package body Ricemath_Measured_Crossflow_Exact is
   function Crossflow_Unmixed_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Unmixed.Crossflow_Unmixed_Effectiveness (X (1), X (2)));
   begin
      return
        Diff.Propagate
          (F'Access, [Ntu.Value, Cr.Value, 0.0, 0.0], [Ntu.Std_Dev, Cr.Std_Dev, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0], [Real'Last, 1.0, 0.0, 0.0], 2, "Ntu,Cr", Corr);
   end Crossflow_Unmixed_Effectiveness;

   function Crossflow_Unmixed_Effectiveness
     (Ntu, Cr : Measured) return Measured_Result
   is (Crossflow_Unmixed_Effectiveness (Ntu, Cr, Identity (2)));

   function Crossflow_Unmixed_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Inverse.Crossflow_Unmixed_Ntu (X (1), X (2)));
   begin
      return
        Diff.Propagate
          (F'Access, [Effectiveness.Value, Cr.Value, 0.0, 0.0], [Effectiveness.Std_Dev, Cr.Std_Dev, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0], 2, "Effectiveness,Cr", Corr);
   end Crossflow_Unmixed_Ntu;

   function Crossflow_Unmixed_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result
   is (Crossflow_Unmixed_Ntu (Effectiveness, Cr, Identity (2)));

   function Crossflow_Both_Mixed_Effectiveness
     (Ntu, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Mixed.Crossflow_Both_Mixed_Effectiveness (X (1), X (2)));
   begin
      return
        Diff.Propagate
          (F'Access, [Ntu.Value, Cr.Value, 0.0, 0.0], [Ntu.Std_Dev, Cr.Std_Dev, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0], [Real'Last, 1.0, 0.0, 0.0], 2, "Ntu,Cr", Corr);
   end Crossflow_Both_Mixed_Effectiveness;

   function Crossflow_Both_Mixed_Effectiveness
     (Ntu, Cr : Measured) return Measured_Result
   is (Crossflow_Both_Mixed_Effectiveness (Ntu, Cr, Identity (2)));

   function Crossflow_Both_Mixed_Ntu
     (Effectiveness, Cr : Measured; Corr : Correlation) return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Mixed.Crossflow_Both_Mixed_Ntu (X (1), X (2)));
   begin
      return
        Diff.Propagate
          (F'Access, [Effectiveness.Value, Cr.Value, 0.0, 0.0], [Effectiveness.Std_Dev, Cr.Std_Dev, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0], 2, "Effectiveness,Cr", Corr);
   end Crossflow_Both_Mixed_Ntu;

   function Crossflow_Both_Mixed_Ntu
     (Effectiveness, Cr : Measured) return Measured_Result
   is (Crossflow_Both_Mixed_Ntu (Effectiveness, Cr, Identity (2)));

end Ricemath_Measured_Crossflow_Exact;
