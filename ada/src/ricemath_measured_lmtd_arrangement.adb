package body Ricemath_Measured_Lmtd_Arrangement is
   use Diff;

   function Mean_Temperature_Difference
     (A          : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In   : Measured;
      T_Hot_Out  : Measured;
      T_Cold_In  : Measured;
      T_Cold_Out : Measured;
      Corr       : Correlation) return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Mean_Temperature_Difference
               (A, X (1), X (2), X (3), X (4))));
      function Run is new
        Propagate
          (4,
           1,
           "t_hot_in,t_hot_out,t_cold_in,t_cold_out",
           "xxxx",
           Call);
   begin
      return
        Run
          ([T_Hot_In.Value,
            T_Hot_Out.Value,
            T_Cold_In.Value,
            T_Cold_Out.Value,
            others => 0.0],
           [T_Hot_In.Std_Dev,
            T_Hot_Out.Std_Dev,
            T_Cold_In.Std_Dev,
            T_Cold_Out.Std_Dev,
            others => 0.0],
           Corr) (1);
   end Mean_Temperature_Difference;

   function Mean_Temperature_Difference
     (A          : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In   : Measured;
      T_Hot_Out  : Measured;
      T_Cold_In  : Measured;
      T_Cold_Out : Measured) return Measured_Result
   is (Mean_Temperature_Difference
         (A, T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, Identity (4)));

   function Ua_From_Temperatures
     (A          : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In   : Measured;
      T_Hot_Out  : Measured;
      T_Cold_In  : Measured;
      T_Cold_Out : Measured;
      Duty       : Measured;
      Corr       : Correlation) return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift
            (Plain.Ua_From_Temperatures
               (A, X (1), X (2), X (3), X (4), X (5))));
      function Run is new
        Propagate
          (5,
           1,
           "t_hot_in,t_hot_out,t_cold_in,t_cold_out,duty",
           "xxxxp",
           Call);
   begin
      return
        Run
          ([T_Hot_In.Value,
            T_Hot_Out.Value,
            T_Cold_In.Value,
            T_Cold_Out.Value,
            Duty.Value,
            others => 0.0],
           [T_Hot_In.Std_Dev,
            T_Hot_Out.Std_Dev,
            T_Cold_In.Std_Dev,
            T_Cold_Out.Std_Dev,
            Duty.Std_Dev,
            others => 0.0],
           Corr) (1);
   end Ua_From_Temperatures;

   function Ua_From_Temperatures
     (A          : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In   : Measured;
      T_Hot_Out  : Measured;
      T_Cold_In  : Measured;
      T_Cold_Out : Measured;
      Duty       : Measured) return Measured_Result
   is (Ua_From_Temperatures
         (A, T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, Duty, Identity (5)));

   function P_And_R
     (T_In        : Measured;
      T_Out       : Measured;
      T_Other_In  : Measured;
      T_Other_Out : Measured;
      Corr        : Correlation) return Measured_Results
   is
      function Call (X : Vec) return Outs;

      function Call (X : Vec) return Outs is
         R : constant Plain.Pr_Result :=
           Plain.P_And_R (X (1), X (2), X (3), X (4));
      begin
         return
           (if R.Ok
            then (Ok => True, V => [R.P, R.R, others => 0.0])
            else (Ok => False, Failure => R.Failure));
      end Call;

      function Run is new
        Propagate (4, 2, "t_in,t_out,t_other_in,t_other_out", "xxxx", Call);
   begin
      return
        Run
          ([T_In.Value,
            T_Out.Value,
            T_Other_In.Value,
            T_Other_Out.Value,
            others => 0.0],
           [T_In.Std_Dev,
            T_Out.Std_Dev,
            T_Other_In.Std_Dev,
            T_Other_Out.Std_Dev,
            others => 0.0],
           Corr);
   end P_And_R;

   function P_And_R
     (T_In        : Measured;
      T_Out       : Measured;
      T_Other_In  : Measured;
      T_Other_Out : Measured) return Measured_Results
   is (P_And_R (T_In, T_Out, T_Other_In, T_Other_Out, Identity (4)));

end Ricemath_Measured_Lmtd_Arrangement;
