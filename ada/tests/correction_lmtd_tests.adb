with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Support;
with Ricemath_Floats;
with Ricemath_Ht_Hx;
with Ricemath_Correction;
with Ricemath_Lmtd;
procedure Correction_Lmtd_Tests with SPARK_Mode => Off is
   --  Given fixture rows, replay both precisions with the Rust bounds and error names.
   generic type Real is digits <>;
   procedure Checks;
   procedure Checks is
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package Math is new Ricemath_Floats (Real);
      package F is new Fixture_Support (Real, Types);
      package C is new Ricemath_Correction (Real, Types);
      package L is new Ricemath_Lmtd (Real, Types);
      use Ricemath_Ht_Hx; use C; use L;
      subtype Result is Types.Result;
      use type Types.Result;
      function Error_Key (Y : Result) return String is
        (if Y.Ok then "-" elsif Y.Failure.Kind = Invalid_Input then
          "InvalidInput:" & Image (Y.Failure.Name) elsif Y.Failure.Kind = No_Value then "NoValue" else "NoConvergence");
      type Id is (Factor, Max_P, Log_Mean, Counter, Parallel);
      Current : Id := Factor;
      function Evaluate (Variant : String; Args : F.Real_Array) return Result is
      begin
         return (case Current is
           when Factor => Shell_Tube_Correction_Factor (Args (1), Args (2), Natural'Value (Variant)),
           when Max_P => Shell_Tube_Max_P (Args (1), Natural'Value (Variant)),
           when Log_Mean => Log_Mean_Temperature_Difference (Args (1), Args (2)),
           when Counter => Counterflow_Lmtd (Args (1), Args (2), Args (3), Args (4)),
           when Parallel => Parallel_Flow_Lmtd (Args (1), Args (2), Args (3), Args (4)));
      end Evaluate;
      procedure Replay is new F.Replay (Evaluate);
      Suffix : constant String := (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      T : constant F.Table := F.Read ("../tests/fixtures/values" & Suffix);
      Counts : constant array (Id) of Natural := [248, 34, 81, 22, 20];
      Errors : constant array (Id) of Natural :=
        [32, 4, (if Real'Machine_Mantissa = 24 then 9 else 8), 14, 13];
      Report : F.Report;
      function Got (X : Result) return Real is
      begin
         Assert (X.Ok, (if X.Ok then "value" else Message (X.Failure)));
         return X.Value;
      end Got;
      procedure Bad (X : Result; Name : String := "") is
      begin
         Assert (not X.Ok, "expected error");
         Assert ((if Name = "" then X.Failure.Kind = No_Value else
           X.Failure.Kind = Invalid_Input and then Image (X.Failure.Name) = Name), "error field " & Name);
      end Bad;
      function Arrangement_Of (S : String) return Arrangement is
      begin
         if S = "cf" or S = "Counterflow" then return (Kind => Counterflow);
         elsif S = "pf" or S = "ParallelFlow" then return (Kind => Parallel_Flow);
         elsif S = "cu" or S = "CrossflowUnmixed" then return (Kind => Crossflow_Unmixed);
         elsif S = "cmaxm" or S = "CrossflowCmaxMixed" then return (Kind => Crossflow_Cmax_Mixed);
         elsif S = "cminm" or S = "CrossflowCminMixed" then return (Kind => Crossflow_Cmin_Mixed);
         elsif S'Length = 3 and then S (S'First .. S'First + 1) = "st" then
            return (Shell_Tube, Natural'Value (S (S'Last .. S'Last)));
         else return (Kind => Crossflow_Both_Mixed);
         end if;
      end Arrangement_Of;
      procedure Extra_Replay (Mean : Boolean) is
         Data : constant F.Table := F.Read ("../tests/data/" &
           (if Mean then "mean_difference" else "correction_any") & Suffix);
         Good, Errors : Natural := 0;
         Y : Result; PR, Other : Pr_Result;
         A : F.Real_Array (1 .. 5) := [others => 0.0];
         O, Scale, Bound, X : Long_Float;
      begin
         for Row of Data.Rows loop
            declare
               function Cell (S : String) return String is (F.Get (Data, Row, S));
               Name : constant String := Cell ("function");
               Arr : constant Arrangement := Arrangement_Of (Cell ("arrangement"));
            begin
               for I in 1 .. (if Mean then 5 else 2) loop
                  A (I) := F.Number (Cell ("a" & Character'Val (48 + I)));
               end loop;
               if not Mean then Y := Correction_Factor (Arr, A (1), A (2));
               elsif Name = "p_and_r" then
                  PR := P_And_R (A (1), A (2), A (3), A (4));
                  Y := (if PR.Ok then Types.Success
                    ((if Cell ("a6") = "0" then PR.P else PR.R)) else Types.Failure (PR.Failure));
               elsif Name = "mean_temperature_difference" then
                  Y := Mean_Temperature_Difference (Arr, A (1), A (2), A (3), A (4));
               else Y := Ua_From_Temperatures (Arr, A (1), A (2), A (3), A (4), A (5));
               end if;
               Assert (Error_Key (Y) = Cell ("error"), Name & Row.Line'Image & " error");
               if Y.Ok then
                  Good := Good + 1;
                  O := F.Oracle (Cell ("o")); Scale := F.Oracle (Cell ("scale"));
                  Bound := F.Oracle (Cell ("k")) * Long_Float (Math.Epsilon) * Scale;
                  X := F.Oracle (Cell ("x"));
                  Assert (abs (Long_Float (Y.Value) - O) <= Bound, Name & Row.Line'Image & " O");
                  Assert (abs (Long_Float (Y.Value) - X) <= Bound + abs (X - O), Name & " X");
                  if Mean and then Name /= "p_and_r" then
                     --  Given valid stream ends, swapping streams preserves P*R and reciprocal R.
                     PR := P_And_R (A (3), A (4), A (1), A (2));
                     Other := P_And_R (A (1), A (2), A (3), A (4));
                     Assert (PR.Ok, "cold stream ratios exist");
                     if PR.R > 0.0 then
                        Assert (Other.Ok, "other stream ratios exist");
                        Assert (abs (PR.P * PR.R - Other.P) <= 4096.0 * Math.Epsilon and
                          abs (PR.R * Other.R - 1.0) <= 4096.0 * Math.Epsilon, "stream ratios");
                     else
                        Assert (not Other.Ok, "unchanged stream has no capacity ratio");
                     end if;
                     Assert (Got (Ua_From_Temperatures (Arr, A (1), A (2), A (3), A (4), 0.0)) = 0.0,
                       "zero duty gives zero conductance");
                  end if;
               else Errors := Errors + 1;
               end if;
            end;
         end loop;
         Assert (Good > 0 and Errors > 0, "extra replay coverage");
         if Mean then Assert (Good = 480 and Errors = 29, "mean replay counts"); end if;
      end Extra_Replay;
      type Positive_Array is array (Positive range <>) of Positive;
      type Grid is array (Positive range <>) of Real;
      procedure Correction_Properties is
         Limit, Previous, Y, Other, P : Real;
      begin
         for N of Positive_Array'[1, 2, 4] loop
            for R of Grid'[0.0, 0.5, 1.0, 2.0, 4.0] loop
               Assert (Got (Shell_Tube_Correction_Factor (0.0, R, N)) = 1.0, "zero P");
            end loop;
            for P of Grid'[0.0, 0.2, 0.5, 0.9] loop
               Assert (Got (Shell_Tube_Correction_Factor (P, 0.0, N)) = 1.0, "zero R");
            end loop;
            for R of Grid'[0.5, 1.0, 2.0] loop
               Limit := Got (Shell_Tube_Max_P (R, N)); Previous := 2.0;
               for Fraction of Grid'[0.1, 0.4, 0.7, 0.95] loop
                  Y := Got (Shell_Tube_Correction_Factor (Fraction * Limit, R, N));
                  Assert (Y > 0.0 and Y < Previous, "F falls with P"); Previous := Y;
               end loop;
               Bad (Shell_Tube_Correction_Factor (1.001 * Limit, R, N));
               for P of Grid'[0.1, 0.2] loop
                  Y := Got (Shell_Tube_Correction_Factor (P, R, N));
                  Other := Got (Shell_Tube_Correction_Factor (P * R, 1.0 / R, N));
                  Assert (abs (Y - Other) <= Real'Max (1.0e-12, 32.0 * Math.Epsilon) * Y, "stream swap");
               end loop;
            end loop;
         end loop;
         Y := Got (Shell_Tube_Correction_Factor (0.4, 1.0, 1));
         for R of Grid'[1.0 - Real (1.0e-9), 1.0 + Real (1.0e-9)] loop
            Assert (abs (Got (Shell_Tube_Correction_Factor (0.4, R, 1)) - Y) <
              Real'Max (1.0e-8, 32.0 * Math.Epsilon), "R=1 continuity");
         end loop;
         for R of Grid'[0.25, 0.5, 1.0, 2.0, 4.0] loop
            Previous := 2.0;
            for I in 1 .. 20 loop
               P := Real (0.01) * Real (I);
               if 1.0 - P > R * P then
                  Y := Got (Correction_Factor ((Kind => Parallel_Flow), P, R));
                  Other := Got (Parallel_Flow_Lmtd (1.0, 1.0 - P, 0.0, R * P)) /
                    Got (Counterflow_Lmtd (1.0, 1.0 - P, 0.0, R * P));
                  Assert (abs (Y - Other) <= Real'Max (1.0e-10, 64.0 * Math.Epsilon), "parallel F");
                  Assert (Y > 0.0 and Y <= 1.0 and Y <= Previous, "parallel F falls"); Previous := Y;
                  Assert (Correction_Factor ((Shell_Tube, 2), P, R) =
                    Shell_Tube_Correction_Factor (P, R, 2), "shell dispatcher");
               end if;
            end loop;
         end loop;
      end Correction_Properties;
      procedure Lmtd_Properties is
         A, B, Y, Expected : Real;
         PR : Pr_Result;
      begin
         for I in 1 .. 5 loop
            A := (case I is when 1 => 1.0, when 2 => 10.0, when 3 => 1.0e-3,
              when 4 => 7.0, when others => 1.0);
            B := (case I is when 1 => 4.0, when 2 => 10.5, when 3 => 1.0e3,
              when 4 => 7.0, when others => 1.0 + 2.0**(-30));
            Y := Got (Log_Mean_Temperature_Difference (A, B));
            Assert (Y = Got (Log_Mean_Temperature_Difference (B, A)), "symmetry");
            Assert (Y >= Math.Sqrt (A * B) and Y <= (A + B) / 2.0, "mean bounds");
            Expected := 3.0 * Y;
            Assert (abs (Got (Log_Mean_Temperature_Difference (3.0 * A, 3.0 * B)) - Expected)
              <= 4.0 * Math.Epsilon * Expected, "scaling");
         end loop;
         Assert (Got (Log_Mean_Temperature_Difference (7.0, 7.0)) = 7.0, "equal ends");
         PR := P_And_R (20.0, 40.0, 100.0, 80.0);
         Assert (PR.Ok and then PR.P = 0.25 and then PR.R = 1.0, "P and R");
         Assert (Got (Mean_Temperature_Difference ((Kind => Counterflow), 100.0, 80.0, 20.0, 40.0)) = 60.0, "mean");
         Assert (Got (Ua_From_Temperatures ((Kind => Counterflow), 100.0, 80.0, 20.0, 40.0, 120.0)) = 2.0, "UA");
      end Lmtd_Properties;
      procedure Input_Order is
         Nan : constant Real := F.Number ("nan");
         A : F.Real_Array (1 .. 4);
         Names : constant array (1 .. 4) of Text :=
           [To_Text ("t_hot_in"), To_Text ("t_hot_out"), To_Text ("t_cold_in"), To_Text ("t_cold_out")];
      begin
         for I in 1 .. 4 loop
            A := [others => 0.0]; A (I .. 4) := [others => Nan];
            Bad (Counterflow_Lmtd (A (1), A (2), A (3), A (4)), Image (Names (I)));
            Bad (Parallel_Flow_Lmtd (A (1), A (2), A (3), A (4)), Image (Names (I)));
         end loop;
         Bad (Counterflow_Lmtd (100.0, 30.0, 40.0, 105.0));
         Bad (Log_Mean_Temperature_Difference (0.0, Nan), "dt_a");
         Bad (Shell_Tube_Correction_Factor (1.5, Nan, 0), "p");
         Bad (Shell_Tube_Correction_Factor (0.0, Nan, 0), "r");
         Bad (Shell_Tube_Correction_Factor (0.0, 0.0, 0), "shell_passes");
         Bad (Correction_Factor ((Kind => Crossflow_Both_Mixed), 0.0, 0.0), "arrangement");
         Assert (Message (Log_Mean_Temperature_Difference (0.0, Nan).Failure) =
           "invalid input dt_a: must be finite and greater than 0", "positive check text");
         Assert (Message (Shell_Tube_Correction_Factor (0.0, 0.0, 0).Failure) =
           "invalid input shell_passes: must be at least 1", "shell count text");
         Bad (Ua_From_Temperatures ((Kind => Crossflow_Both_Mixed), Nan, 0.0, 0.0, 0.0, -1.0), "t_hot_in");
         Bad (Ua_From_Temperatures ((Kind => Crossflow_Both_Mixed), 100.0, 80.0, 20.0, 40.0, -1.0), "duty");
      end Input_Order;
   begin
      for I in Id loop
         Current := I; Replay (T, (case I is
           when Factor => "shell_tube_correction_factor", when Max_P => "shell_tube_max_p",
           when Log_Mean => "log_mean_temperature_difference", when Counter => "counterflow_lmtd",
           when Parallel => "parallel_flow_lmtd"), Report);
         Assert (Report.Rows = Counts (I) and Report.Error_Rows = Errors (I), "fixture counts " & I'Image);
      end loop;
      Extra_Replay (False); Extra_Replay (True);
      Correction_Properties; Lmtd_Properties; Input_Order;
   end Checks;
   procedure Single is new Checks (Float);
   procedure Double is new Checks (Long_Float);
begin
   Single; Double;
end Correction_Lmtd_Tests;
