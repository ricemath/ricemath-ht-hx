with Ricemath_Floats;

package body Ricemath_Measured_Lmtd is
   package Math is new Ricemath_Floats (Real);
   use Math;

   function Name (I : Positive; N : Positive) return String
   is (if N = 2
       then (if I = 1 then "dt_a" else "dt_b")
       else
         (case I is
            when 1      => "t_hot_in",
            when 2      => "t_hot_out",
            when 3      => "t_cold_in",
            when others => "t_cold_out"));

   --  L = (a - b) / ln (a / b); at a = b the limit 1/2 with a series in x = (a - b) / (a + b).
   function Partials (A, B, L : Real) return Gradient is
      X : constant Real := (A - B) / (A + B);
   begin
      if abs X < 1.0E-3 then
         declare
            X2 : constant Real := X * X;
            C  : constant Real := 1.0 - X2 / 3.0 + 4.0 * X2 * X2 / 45.0;
            D  : constant Real := -2.0 * X / 3.0 + 16.0 * X * X2 / 45.0;
         begin
            return
              [0.5 * (C + (1.0 - X) * D),
               0.5 * (C - (1.0 + X) * D),
               0.0,
               0.0,
               0.0,
               0.0];
         end;
      end if;
      declare
         Lg : constant Real := Ln (A / B);
      begin
         return [(1.0 - L / A) / Lg, (L / B - 1.0) / Lg, 0.0, 0.0, 0.0, 0.0];
      end;
   end Partials;

   --  The checks, the near_limit note and the propagation shared by the three functions.
   --  A and Bb are the ends of the log mean with the std_dev of the end as input.
   function Finish
     (B     : Types.Result;
      A, Bb : Measured;
      G     : Gradient;
      U     : Gradient;
      N     : Positive;
      Corr  : Correlation) return Measured_Result
   is
      Bad  : constant Natural := Bad_Std_Dev (U, N);
      Note : String (1 .. 96) := [others => ' '];
      Last : Natural := 0;

      procedure Add (Text : String);

      procedure Add (Text : String) is
         Join : constant String :=
           (if Last = 0 then Text else Note (1 .. Last) & "; " & Text);
      begin
         Last := Natural'Min (Join'Length, Note'Last);
         Note (1 .. Last) := Join (Join'First .. Join'First + Last - 1);
      end Add;
   begin
      if not B.Ok then
         return (Ok => False, Failure => B.Failure);
      end if;
      if Bad /= 0 then
         return
           (Ok      => False,
            Failure =>
              Ricemath_Ht_Hx.Invalid
                ("std_dev",
                 "std_dev of "
                 & Name (Bad, N)
                 & " must be finite, at least 0"));
      end if;
      if Corr'Length (1) /= N or else Corr'Length (2) /= N then
         return
           (Ok      => False,
            Failure =>
              Ricemath_Ht_Hx.Invalid
                ("correlation", "must have one row and column per input"));
      end if;
      --  Standard deviation of each end, from the inputs and the correlation of the plain call.
      declare
         Ends : constant array (1 .. 2) of Measured := [A, Bb];
      begin
         for I in Ends'Range loop
            if Ends (I).Value - 2.0 * Ends (I).Std_Dev <= 0.0 then
               Add
                 ("near_limit: "
                  & (if N = 2
                     then Name (I, 2)
                     else (if I = 1 then "hot-in end" else "hot-out end"))
                  & " +/- 2 std_dev reaches 0");
            end if;
         end loop;
      end;
      return
        Make
          (B.Value,
           Combined (G, U, N, Corr),
           G,
           (if Last = 0 then None else Near_Limit),
           Note (1 .. Last));
   end Finish;

   function Log_Mean_Temperature_Difference
     (Dt_A, Dt_B : Measured; Corr : Correlation) return Measured_Result
   is
      B : constant Types.Result :=
        Plain.Log_Mean_Temperature_Difference (Dt_A.Value, Dt_B.Value);
   begin
      return
        Finish
          (B,
           Dt_A,
           Dt_B,
           (if B.Ok
            then Partials (Dt_A.Value, Dt_B.Value, B.Value)
            else [others => 0.0]),
           [Dt_A.Std_Dev, Dt_B.Std_Dev, 0.0, 0.0, 0.0, 0.0],
           2,
           Corr);
   end Log_Mean_Temperature_Difference;

   function Log_Mean_Temperature_Difference
     (Dt_A, Dt_B : Measured) return Measured_Result
   is (Log_Mean_Temperature_Difference (Dt_A, Dt_B, Identity (2)));

   --  Counterflow ends: hot-in minus cold-out, hot-out minus cold-in.
   function Counterflow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured;
      Corr                                       : Correlation)
      return Measured_Result
   is
      B  : constant Types.Result :=
        Plain.Counterflow_Lmtd
          (T_Hot_In.Value, T_Hot_Out.Value, T_Cold_In.Value, T_Cold_Out.Value);
      Ea : constant Real := T_Hot_In.Value - T_Cold_Out.Value;
      Eb : constant Real := T_Hot_Out.Value - T_Cold_In.Value;
      P  : constant Gradient :=
        (if B.Ok then Partials (Ea, Eb, B.Value) else [others => 0.0]);
   begin
      return
        Finish
          (B,
           (Ea, Sqrt (T_Hot_In.Std_Dev**2 + T_Cold_Out.Std_Dev**2)),
           (Eb, Sqrt (T_Hot_Out.Std_Dev**2 + T_Cold_In.Std_Dev**2)),
           [P (1), P (2), -P (2), -P (1), 0.0, 0.0],
           [T_Hot_In.Std_Dev,
            T_Hot_Out.Std_Dev,
            T_Cold_In.Std_Dev,
            T_Cold_Out.Std_Dev,
            0.0,
            0.0],
           4,
           Corr);
   end Counterflow_Lmtd;

   function Counterflow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured)
      return Measured_Result
   is (Counterflow_Lmtd
         (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, Identity (4)));

   --  Parallel-flow ends: hot-in minus cold-in, hot-out minus cold-out.
   function Parallel_Flow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured;
      Corr                                       : Correlation)
      return Measured_Result
   is
      B  : constant Types.Result :=
        Plain.Parallel_Flow_Lmtd
          (T_Hot_In.Value, T_Hot_Out.Value, T_Cold_In.Value, T_Cold_Out.Value);
      Ea : constant Real := T_Hot_In.Value - T_Cold_In.Value;
      Eb : constant Real := T_Hot_Out.Value - T_Cold_Out.Value;
      P  : constant Gradient :=
        (if B.Ok then Partials (Ea, Eb, B.Value) else [others => 0.0]);
   begin
      return
        Finish
          (B,
           (Ea, Sqrt (T_Hot_In.Std_Dev**2 + T_Cold_In.Std_Dev**2)),
           (Eb, Sqrt (T_Hot_Out.Std_Dev**2 + T_Cold_Out.Std_Dev**2)),
           [P (1), P (2), -P (1), -P (2), 0.0, 0.0],
           [T_Hot_In.Std_Dev,
            T_Hot_Out.Std_Dev,
            T_Cold_In.Std_Dev,
            T_Cold_Out.Std_Dev,
            0.0,
            0.0],
           4,
           Corr);
   end Parallel_Flow_Lmtd;

   function Parallel_Flow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured)
      return Measured_Result
   is (Parallel_Flow_Lmtd
         (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, Identity (4)));
end Ricemath_Measured_Lmtd;
