package body Ricemath_Measured_Shell_Tube is
   function Shell_Tube_Effectiveness
     (Ntu, Cr : Measured; Shell_Passes : Plain.Count; Corr : Correlation)
      return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Plain.Shell_Tube_Effectiveness (X (1), X (2), Shell_Passes));
   begin
      return
        Diff.Propagate
          (F'Access,
           [Ntu.Value, Cr.Value, 0.0, 0.0],
           [Ntu.Std_Dev, Cr.Std_Dev, 0.0, 0.0],
           [0.0, 0.0, 0.0, 0.0],
           [Real'Last, 1.0, 0.0, 0.0],
           2,
           "Ntu,Cr",
           Corr);
   end Shell_Tube_Effectiveness;

   function Shell_Tube_Effectiveness
     (Ntu, Cr : Measured; Shell_Passes : Plain.Count) return Measured_Result
   is (Shell_Tube_Effectiveness (Ntu, Cr, Shell_Passes, Identity (2)));

   function Shell_Tube_Ntu
     (Effectiveness, Cr : Measured; Shell_Passes : Plain.Count; Corr : Correlation)
      return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Plain.Shell_Tube_Ntu (X (1), X (2), Shell_Passes));
   begin
      return
        Diff.Propagate
          (F'Access,
           [Effectiveness.Value, Cr.Value, 0.0, 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, 0.0, 0.0],
           [0.0, 0.0, 0.0, 0.0],
           [1.0, 1.0, 0.0, 0.0],
           2,
           "Effectiveness,Cr",
           Corr);
   end Shell_Tube_Ntu;

   function Shell_Tube_Ntu
     (Effectiveness, Cr : Measured; Shell_Passes : Plain.Count) return Measured_Result
   is (Shell_Tube_Ntu (Effectiveness, Cr, Shell_Passes, Identity (2)));

   function Series_Counterflow_Effectiveness
     (Unit_Effectiveness, Cr : Measured; Units : Plain.Count; Corr : Correlation)
      return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Plain.Series_Counterflow_Effectiveness (X (1), X (2), Units));
   begin
      return
        Diff.Propagate
          (F'Access,
           [Unit_Effectiveness.Value, Cr.Value, 0.0, 0.0],
           [Unit_Effectiveness.Std_Dev, Cr.Std_Dev, 0.0, 0.0],
           [0.0, 0.0, 0.0, 0.0],
           [1.0, 1.0, 0.0, 0.0],
           2,
           "Unit_Effectiveness,Cr",
           Corr);
   end Series_Counterflow_Effectiveness;

   function Series_Counterflow_Effectiveness
     (Unit_Effectiveness, Cr : Measured; Units : Plain.Count) return Measured_Result
   is (Series_Counterflow_Effectiveness (Unit_Effectiveness, Cr, Units, Identity (2)));

   function Series_Counterflow_Unit_Effectiveness
     (Effectiveness, Cr : Measured; Units : Plain.Count; Corr : Correlation)
      return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Plain.Series_Counterflow_Unit_Effectiveness (X (1), X (2), Units));
   begin
      return
        Diff.Propagate
          (F'Access,
           [Effectiveness.Value, Cr.Value, 0.0, 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, 0.0, 0.0],
           [0.0, 0.0, 0.0, 0.0],
           [1.0, 1.0, 0.0, 0.0],
           2,
           "Effectiveness,Cr",
           Corr);
   end Series_Counterflow_Unit_Effectiveness;

   function Series_Counterflow_Unit_Effectiveness
     (Effectiveness, Cr : Measured; Units : Plain.Count) return Measured_Result
   is (Series_Counterflow_Unit_Effectiveness (Effectiveness, Cr, Units, Identity (2)));

   function Series_Parallel_Effectiveness
     (Unit_Effectiveness, Cr : Measured; Units : Plain.Count; Corr : Correlation)
      return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Plain.Series_Parallel_Effectiveness (X (1), X (2), Units));
   begin
      return
        Diff.Propagate
          (F'Access,
           [Unit_Effectiveness.Value, Cr.Value, 0.0, 0.0],
           [Unit_Effectiveness.Std_Dev, Cr.Std_Dev, 0.0, 0.0],
           [0.0, 0.0, 0.0, 0.0],
           [1.0, 1.0, 0.0, 0.0],
           2,
           "Unit_Effectiveness,Cr",
           Corr);
   end Series_Parallel_Effectiveness;

   function Series_Parallel_Effectiveness
     (Unit_Effectiveness, Cr : Measured; Units : Plain.Count) return Measured_Result
   is (Series_Parallel_Effectiveness (Unit_Effectiveness, Cr, Units, Identity (2)));

   function Series_Parallel_Unit_Effectiveness
     (Effectiveness, Cr : Measured; Units : Plain.Count; Corr : Correlation)
      return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Plain.Series_Parallel_Unit_Effectiveness (X (1), X (2), Units));
   begin
      return
        Diff.Propagate
          (F'Access,
           [Effectiveness.Value, Cr.Value, 0.0, 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, 0.0, 0.0],
           [0.0, 0.0, 0.0, 0.0],
           [1.0, 1.0, 0.0, 0.0],
           2,
           "Effectiveness,Cr",
           Corr);
   end Series_Parallel_Unit_Effectiveness;

   function Series_Parallel_Unit_Effectiveness
     (Effectiveness, Cr : Measured; Units : Plain.Count) return Measured_Result
   is (Series_Parallel_Unit_Effectiveness (Effectiveness, Cr, Units, Identity (2)));

end Ricemath_Measured_Shell_Tube;
