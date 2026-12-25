package body Ricemath_Measured_Arrangement is
   function Correction_Factor
     (A : Ricemath_Ht_Hx.Arrangement; P, R : Measured; Corr : Correlation)
      return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Plain_Correction.Correction_Factor (A, X (1), X (2)));
   begin
      return
        Diff.Propagate
          (F'Access,
           [P.Value, R.Value, 0.0, 0.0],
           [P.Std_Dev, R.Std_Dev, 0.0, 0.0],
           [0.0, 0.0, 0.0, 0.0],
           [1.0, Real'Last, 0.0, 0.0],
           2,
           "P,R",
           Corr);
   end Correction_Factor;

   function Correction_Factor
     (A : Ricemath_Ht_Hx.Arrangement; P, R : Measured) return Measured_Result
   is (Correction_Factor (A, P, R, Identity (2)));

   function Mean_Temperature_Difference
     (A                                          : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured;
      Corr                                       : Correlation)
      return Measured_Result
   is
      function F (X : Gradient) return Types.Result
      is (Plain_Lmtd.Mean_Temperature_Difference (A, X (1), X (2), X (3), X (4)));
   begin
      return
        Diff.Propagate
          (F'Access,
           [T_Hot_In.Value, T_Hot_Out.Value, T_Cold_In.Value, T_Cold_Out.Value],
           [T_Hot_In.Std_Dev, T_Hot_Out.Std_Dev, T_Cold_In.Std_Dev, T_Cold_Out.Std_Dev],
           [-Real'Last, -Real'Last, -Real'Last, -Real'Last],
           [Real'Last, Real'Last, Real'Last, Real'Last],
           4,
           "T_Hot_In,T_Hot_Out,T_Cold_In,T_Cold_Out",
           Corr);
   end Mean_Temperature_Difference;

   function Mean_Temperature_Difference
     (A                                          : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured)
      return Measured_Result
   is (Mean_Temperature_Difference (A, T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, Identity (4)));

   function Effectiveness
     (Layout : Ricemath_Ht_Hx.Arrangement; Ntu, Cr : Measured; Corr : Correlation)
      return Measured_Result
   is
      function F (X : Gradient) return Types.Result is (Plain_Rating.Effectiveness (Layout, X (1), X (2)));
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
   end Effectiveness;

   function Effectiveness
     (Layout : Ricemath_Ht_Hx.Arrangement; Ntu, Cr : Measured) return Measured_Result
   is (Effectiveness (Layout, Ntu, Cr, Identity (2)));
end Ricemath_Measured_Arrangement;
