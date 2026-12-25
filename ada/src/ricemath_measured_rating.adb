package body Ricemath_Measured_Rating is
   use Diff;

   function Effectiveness
     (Layout  : Ricemath_Ht_Hx.Arrangement;
      Ntu, Cr : Measured;
      Corr    : Correlation) return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift (Plain.Effectiveness (Layout, X (1), X (2))));
      function Run is new Propagate (2, 1, "ntu,cr", "pu", Call);
   begin
      return
        Run
          ([Ntu.Value, Cr.Value, others => 0.0],
           [Ntu.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Effectiveness;

   function Effectiveness
     (Layout : Ricemath_Ht_Hx.Arrangement; Ntu, Cr : Measured)
      return Measured_Result
   is (Effectiveness (Layout, Ntu, Cr, Identity (2)));

   function Ntu
     (Layout            : Ricemath_Ht_Hx.Arrangement;
      Effectiveness, Cr : Measured;
      Corr              : Correlation) return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift (Plain.Ntu (Layout, X (1), X (2))));
      function Run is new Propagate (2, 1, "effectiveness,cr", "uu", Call);
   begin
      return
        Run
          ([Effectiveness.Value, Cr.Value, others => 0.0],
           [Effectiveness.Std_Dev, Cr.Std_Dev, others => 0.0],
           Corr) (1);
   end Ntu;

   function Ntu
     (Layout : Ricemath_Ht_Hx.Arrangement; Effectiveness, Cr : Measured)
      return Measured_Result
   is (Ntu (Layout, Effectiveness, Cr, Identity (2)));

   function Size_Ua
     (Layout    : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In  : Measured;
      T_Cold_In : Measured;
      C_Hot     : Measured;
      C_Cold    : Measured;
      Duty      : Measured;
      Corr      : Correlation) return Measured_Result
   is
      function Call (X : Vec) return Outs
      is (Lift (Plain.Size_Ua (Layout, X (1), X (2), X (3), X (4), X (5))));
      function Run is new
        Propagate
          (5,
           1,
           "t_hot_in,t_cold_in,c_hot,c_cold,duty",
           "xxppp",
           Call);
   begin
      return
        Run
          ([T_Hot_In.Value,
            T_Cold_In.Value,
            C_Hot.Value,
            C_Cold.Value,
            Duty.Value,
            others => 0.0],
           [T_Hot_In.Std_Dev,
            T_Cold_In.Std_Dev,
            C_Hot.Std_Dev,
            C_Cold.Std_Dev,
            Duty.Std_Dev,
            others => 0.0],
           Corr) (1);
   end Size_Ua;

   function Size_Ua
     (Layout    : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In  : Measured;
      T_Cold_In : Measured;
      C_Hot     : Measured;
      C_Cold    : Measured;
      Duty      : Measured) return Measured_Result
   is (Size_Ua
         (Layout, T_Hot_In, T_Cold_In, C_Hot, C_Cold, Duty, Identity (5)));

   function Rate
     (Layout    : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In  : Measured;
      T_Cold_In : Measured;
      C_Hot     : Measured;
      C_Cold    : Measured;
      Ua        : Measured;
      Corr      : Correlation) return Measured_Results
   is
      function Call (X : Vec) return Outs;

      function Call (X : Vec) return Outs is
         R : constant Plain.Rating_Result :=
           Plain.Rate (Layout, X (1), X (2), X (3), X (4), X (5));
      begin
         return
           (if R.Ok
            then
              (Ok => True,
               V  =>
                 [R.Value.Duty,
                  R.Value.T_Hot_Out,
                  R.Value.T_Cold_Out,
                  others => 0.0])
            else (Ok => False, Failure => R.Failure));
      end Call;

      function Run is new
        Propagate (5, 3, "t_hot_in,t_cold_in,c_hot,c_cold,ua", "xxppp", Call);
   begin
      return
        Run
          ([T_Hot_In.Value,
            T_Cold_In.Value,
            C_Hot.Value,
            C_Cold.Value,
            Ua.Value,
            others => 0.0],
           [T_Hot_In.Std_Dev,
            T_Cold_In.Std_Dev,
            C_Hot.Std_Dev,
            C_Cold.Std_Dev,
            Ua.Std_Dev,
            others => 0.0],
           Corr);
   end Rate;

   function Rate
     (Layout    : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In  : Measured;
      T_Cold_In : Measured;
      C_Hot     : Measured;
      C_Cold    : Measured;
      Ua        : Measured) return Measured_Results
   is (Rate (Layout, T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua, Identity (5)));

   function Counterflow_Temperatures_At
     (T_Hot_In  : Measured;
      T_Cold_In : Measured;
      C_Hot     : Measured;
      C_Cold    : Measured;
      Ua        : Measured;
      Z         : Measured;
      Corr      : Correlation) return Measured_Results
   is
      function Call (X : Vec) return Outs;

      function Call (X : Vec) return Outs is
         R : constant Plain.Pair_Result :=
           Plain.Counterflow_Temperatures_At
             (X (1), X (2), X (3), X (4), X (5), X (6));
      begin
         return
           (if R.Ok
            then (Ok => True, V => [R.T_Hot, R.T_Cold, others => 0.0])
            else (Ok => False, Failure => R.Failure));
      end Call;

      function Run is new
        Propagate
          (6,
           2,
           "t_hot_in,t_cold_in,c_hot,c_cold,ua,z",
           "xxpppu",
           Call);
   begin
      return
        Run
          ([T_Hot_In.Value,
            T_Cold_In.Value,
            C_Hot.Value,
            C_Cold.Value,
            Ua.Value,
            Z.Value],
           [T_Hot_In.Std_Dev,
            T_Cold_In.Std_Dev,
            C_Hot.Std_Dev,
            C_Cold.Std_Dev,
            Ua.Std_Dev,
            Z.Std_Dev],
           Corr);
   end Counterflow_Temperatures_At;

   function Counterflow_Temperatures_At
     (T_Hot_In  : Measured;
      T_Cold_In : Measured;
      C_Hot     : Measured;
      C_Cold    : Measured;
      Ua        : Measured;
      Z         : Measured) return Measured_Results
   is (Counterflow_Temperatures_At
         (T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua, Z, Identity (6)));

   function Parallel_Flow_Temperatures_At
     (T_Hot_In  : Measured;
      T_Cold_In : Measured;
      C_Hot     : Measured;
      C_Cold    : Measured;
      Ua        : Measured;
      Z         : Measured;
      Corr      : Correlation) return Measured_Results
   is
      function Call (X : Vec) return Outs;

      function Call (X : Vec) return Outs is
         R : constant Plain.Pair_Result :=
           Plain.Parallel_Flow_Temperatures_At
             (X (1), X (2), X (3), X (4), X (5), X (6));
      begin
         return
           (if R.Ok
            then (Ok => True, V => [R.T_Hot, R.T_Cold, others => 0.0])
            else (Ok => False, Failure => R.Failure));
      end Call;

      function Run is new
        Propagate
          (6,
           2,
           "t_hot_in,t_cold_in,c_hot,c_cold,ua,z",
           "xxpppu",
           Call);
   begin
      return
        Run
          ([T_Hot_In.Value,
            T_Cold_In.Value,
            C_Hot.Value,
            C_Cold.Value,
            Ua.Value,
            Z.Value],
           [T_Hot_In.Std_Dev,
            T_Cold_In.Std_Dev,
            C_Hot.Std_Dev,
            C_Cold.Std_Dev,
            Ua.Std_Dev,
            Z.Std_Dev],
           Corr);
   end Parallel_Flow_Temperatures_At;

   function Parallel_Flow_Temperatures_At
     (T_Hot_In  : Measured;
      T_Cold_In : Measured;
      C_Hot     : Measured;
      C_Cold    : Measured;
      Ua        : Measured;
      Z         : Measured) return Measured_Results
   is (Parallel_Flow_Temperatures_At
         (T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua, Z, Identity (6)));

end Ricemath_Measured_Rating;
