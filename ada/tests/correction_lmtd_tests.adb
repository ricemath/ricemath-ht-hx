with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Support;
with Ricemath_Floats;
with Ricemath_Ht_Hx;
with Ricemath_Correction;
with Ricemath_Lmtd;
procedure Correction_Lmtd_Tests with SPARK_Mode => Off is
   --  Floating arithmetic checks fixtures and properties in both precisions.
   generic type Real is digits <>;
   procedure Checks;
   procedure Checks is
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package Math is new Ricemath_Floats (Real);
      package F is new Fixture_Support (Real, Types);
      package C is new Ricemath_Correction (Real, Types);
      package L is new Ricemath_Lmtd (Real, Types);
      use Ricemath_Ht_Hx; use C; use L;
      use type Types.Result;
      subtype Result is Types.Result;
      Arr : Arrangement := (Kind => Counterflow);
      N : Natural := 1;
      Select_R : Boolean := False;
      function Got (X : Result) return Real is
      begin
         Assert (X.Ok, (if X.Ok then "value" else Message (X.Failure))); return X.Value;
      end Got;
      procedure Bad (X : Result; Name : String := "") is
      begin
         Assert (not X.Ok, "expected error");
         Assert ((if Name = "" then X.Failure.Kind = No_Value else
           X.Failure.Kind = Invalid_Input and then Image (X.Failure.Name) = Name), "error field " & Name);
      end Bad;
      function Evaluate (Name : String; A : F.Real_Array) return Result is
         PR : Pr_Result;
      begin
         if Name = "shell_tube_correction_factor" then return Shell_Tube_Correction_Factor (A (1), A (2), N);
         elsif Name = "shell_tube_max_p" then return Shell_Tube_Max_P (A (1), N);
         elsif Name = "correction_factor" then return Correction_Factor (Arr, A (1), A (2));
         elsif Name = "log_mean_temperature_difference" then return Log_Mean_Temperature_Difference (A (1), A (2));
         elsif Name = "counterflow_lmtd" then return Counterflow_Lmtd (A (1), A (2), A (3), A (4));
         elsif Name = "parallel_flow_lmtd" then return Parallel_Flow_Lmtd (A (1), A (2), A (3), A (4));
         elsif Name = "mean_temperature_difference" then return Mean_Temperature_Difference (Arr, A (1), A (2), A (3), A (4));
         elsif Name = "ua_from_temperatures" then return Ua_From_Temperatures (Arr, A (1), A (2), A (3), A (4), A (5));
         else
            PR := P_And_R (A (1), A (2), A (3), A (4));
            return (if not PR.Ok then Types.Failure (PR.Failure) else Types.Success
              ((if Select_R then PR.R else PR.P)));
         end if;
      end Evaluate;
      procedure Replay_Row is new F.Replay (Evaluate);
      procedure Replay_File (Path : String; Kind : Natural) is
         Suffix : constant String := (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
         Data : F.Table := F.Read (Path & Suffix);
         One : F.Table;
         Report : F.Report;
         Count, Errors : Natural := 0;
      begin
         if Kind > 0 then
            Data.Columns.Append ("variant"); Data.Columns.Append ("mono");
            if Kind = 1 then
               for I in 3 .. 5 loop Data.Columns.Append ("a" & Character'Val (48 + I)); end loop;
            end if;
         end if;
         One.Columns := Data.Columns;
         for Row of Data.Rows loop
            declare
               Name : constant String := F.Get (Data, Row, "function");
               Tag : constant String := (if Kind = 0 then F.Get (Data, Row, "variant") else
                 F.Get (Data, Row, "arrangement"));
            begin
               if Kind > 0 or else Name in "shell_tube_correction_factor" | "shell_tube_max_p" |
                 "log_mean_temperature_difference" | "counterflow_lmtd" | "parallel_flow_lmtd" then
                  if Kind = 0 then
                     if Name in "shell_tube_correction_factor" | "shell_tube_max_p" then N := Natural'Value (Tag); end if;
                     Row.Fields.Replace_Element (F.Column (Data, "variant"), Name);
                  else
                     Arr := (if Tag in "cf" | "Counterflow" then (Kind => Counterflow)
                       elsif Tag in "pf" | "ParallelFlow" then (Kind => Parallel_Flow)
                       elsif Tag in "cu" | "CrossflowUnmixed" then (Kind => Crossflow_Unmixed)
                       elsif Tag in "cmaxm" | "CrossflowCmaxMixed" then (Kind => Crossflow_Cmax_Mixed)
                       elsif Tag in "cminm" | "CrossflowCminMixed" then (Kind => Crossflow_Cmin_Mixed)
                       elsif Tag'Length = 3 and then Tag (Tag'First .. Tag'First + 1) = "st" then
                         (Shell_Tube, Natural'Value (Tag (Tag'Last .. Tag'Last)))
                       else (Kind => Crossflow_Both_Mixed));
                     Select_R := Kind = 2 and then F.Get (Data, Row, "a6") /= "0";
                     Row.Fields.Append (Name); Row.Fields.Append ("-");
                     if Kind = 1 then for I in 3 .. 5 loop Row.Fields.Append ("-"); end loop; end if;
                  end if;
                  One.Rows.Clear; One.Rows.Append (Row); Replay_Row (One, Name, Report);
                  Count := Count + Report.Rows; Errors := Errors + Report.Error_Rows;
               end if;
            end;
         end loop;
         Assert (Count > Errors and Errors > 0, "fixture coverage " & Path);
         if Kind = 0 then Assert (Count = 405 and Errors = (if Real'Machine_Mantissa = 24 then 72 else 71), "base counts");
         elsif Kind = 2 then Assert (Count = 509 and Errors = 29, "mean counts"); end if;
      end Replay_File;
      --  Given both_mixed_f*.tsv, when each row runs, then F is within 4096 eps or the named error is returned.
      procedure Both_Mixed_Replay is
         Suffix : constant String := (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
         Data : constant F.Table := F.Read ("../tests/data/both_mixed_f" & Suffix);
         Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
         Count : Natural := 0;
      begin
         for Row of Data.Rows loop
            declare
               Got : constant Result := Crossflow_Both_Mixed_Correction_Factor
                 (F.Number (F.Get (Data, Row, "p")), F.Number (F.Get (Data, Row, "r")));
               Key : constant String := F.Get (Data, Row, "error");
            begin
               if Key = "-" then
                  declare
                     O : constant Long_Float := F.Oracle (F.Get (Data, Row, "o"));
                     Y : constant Long_Float := Long_Float (Got.Value);
                  begin
                     Assert (Got.Ok, "value row " & Row.Line'Image);
                     Assert (abs (Y - O) <= 4096.0 * Eps * O and then Y <= 1.0 + 4.0 * Eps, "both-mixed F " & Row.Line'Image);
                  end;
               elsif Key = "NoValue" then
                  Bad (Got);
               else
                  Bad (Got, Key (Key'First + 13 .. Key'Last));
               end if;
               Count := Count + 1;
            end;
         end loop;
         Assert (Count >= 20, "both-mixed rows");
      end Both_Mixed_Replay;
      type Grid is array (Positive range <>) of Real;
      procedure Properties is
         Limit, Prev, Y, Z, A, B, P : Real;
         PR, Other : Pr_Result;
         Nan : constant Real := F.Number ("nan");
         Inputs : F.Real_Array (1 .. 4);
         Names : constant array (1 .. 4) of Text :=
           [To_Text ("t_hot_in"), To_Text ("t_hot_out"), To_Text ("t_cold_in"), To_Text ("t_cold_out")];
      begin
         for N in 1 .. 4 loop
            for R of Grid'[0.0, 0.5, 1.0, 2.0, 4.0] loop
               Assert (Got (Shell_Tube_Correction_Factor (0.0, R, N)) = 1.0, "zero P");
               for P of Grid'[0.0, 0.2, 0.5, 0.9] loop
                  Assert (Got (Shell_Tube_Correction_Factor (P, 0.0, N)) = 1.0, "zero R");
               end loop;
               if R > 0.0 then
                  Limit := Got (Shell_Tube_Max_P (R, N)); Prev := 2.0;
                  for Fraction of Grid'[0.1, 0.4, 0.7, 0.95] loop
                     Y := Got (Shell_Tube_Correction_Factor (Fraction * Limit, R, N));
                     Assert (Y > 0.0 and Y < Prev, "F decreases"); Prev := Y;
                     Z := Got (Shell_Tube_Correction_Factor (Fraction * Limit * R, 1.0 / R, N));
                     Assert (abs (Y - Z) <= Real'Max (1.0e-12, 64.0 * Math.Epsilon) * Y, "stream swap");
                  end loop;
                  Bad (Shell_Tube_Correction_Factor (1.001 * Limit, R, N));
               end if;
            end loop;
         end loop;
         Y := Got (Shell_Tube_Correction_Factor (0.4, 1.0, 1));
         for R of Grid'[1.0 - Real (1.0e-9), 1.0 + Real (1.0e-9)] loop
            Assert (abs (Got (Shell_Tube_Correction_Factor (0.4, R, 1)) - Y) < Real'Max (1.0e-8, 32.0 * Math.Epsilon), "continuity");
         end loop;
         for R of Grid'[0.25, 0.5, 1.0, 2.0, 4.0] loop
            Prev := 2.0;
            for I in 1 .. 20 loop
               P := Real (0.01) * Real (I);
               if 1.0 - P > R * P then
                  Y := Got (Correction_Factor ((Kind => Parallel_Flow), P, R));
                  Z := Got (Parallel_Flow_Lmtd (1.0, 1.0 - P, 0.0, R * P)) / Got (Counterflow_Lmtd (1.0, 1.0 - P, 0.0, R * P));
                  Assert (abs (Y - Z) <= Real'Max (1.0e-10, 64.0 * Math.Epsilon), "parallel F");
                  Assert (Y > 0.0 and Y <= 1.0 and Y <= Prev, "parallel F decreases"); Prev := Y;
                  Assert (Correction_Factor ((Shell_Tube, 2), P, R) = Shell_Tube_Correction_Factor (P, R, 2), "shell dispatch");
               end if;
            end loop;
         end loop;
         PR := P_And_R (20.0, 40.0, 100.0, 80.0); Other := P_And_R (100.0, 80.0, 20.0, 40.0);
         Assert (PR.Ok and then Other.Ok and then PR.P * PR.R = Other.P and then PR.R * Other.R = 1.0, "stream ratios");
         Assert (Got (Mean_Temperature_Difference ((Kind => Counterflow), 100.0, 80.0, 20.0, 40.0)) = 60.0, "mean");
         Assert (Got (Ua_From_Temperatures ((Kind => Counterflow), 100.0, 80.0, 20.0, 40.0, 120.0)) = 2.0, "UA");
         Assert (Got (Ua_From_Temperatures ((Kind => Counterflow), 100.0, 80.0, 20.0, 40.0, 0.0)) = 0.0, "zero duty");
         for I in 1 .. 5 loop
            A := (case I is when 1 => 1.0, when 2 => 10.0, when 3 => 1.0e-3, when 4 => 7.0, when others => 1.0);
            B := (case I is when 1 => 4.0, when 2 => 10.5, when 3 => 1.0e3, when 4 => 7.0, when others => 1.0 + 2.0**(-30));
            Y := Got (Log_Mean_Temperature_Difference (A, B));
            Assert (Y = Got (Log_Mean_Temperature_Difference (B, A)), "symmetry");
            Assert (Y >= Math.Sqrt (A * B) and Y <= (A + B) / 2.0, "bounds");
            Assert (abs (Got (Log_Mean_Temperature_Difference (3.0 * A, 3.0 * B)) - 3.0 * Y) <= 12.0 * Math.Epsilon * Y, "scaling");
         end loop;
         Assert (Got (Log_Mean_Temperature_Difference (7.0, 7.0)) = 7.0, "equal ends");
         for I in 1 .. 4 loop
            Inputs := [others => 0.0]; Inputs (I .. 4) := [others => Nan];
            Bad (Counterflow_Lmtd (Inputs (1), Inputs (2), Inputs (3), Inputs (4)), Image (Names (I)));
            Bad (Parallel_Flow_Lmtd (Inputs (1), Inputs (2), Inputs (3), Inputs (4)), Image (Names (I)));
         end loop;
         Bad (Counterflow_Lmtd (100.0, 30.0, 40.0, 105.0));
         Bad (Log_Mean_Temperature_Difference (0.0, Nan), "dt_a");
         Bad (Shell_Tube_Correction_Factor (1.5, Nan, 0), "p");
         Bad (Shell_Tube_Correction_Factor (0.0, Nan, 0), "r");
         Bad (Shell_Tube_Correction_Factor (0.0, 0.0, 0), "shell_passes");
         Bad (Correction_Factor ((Kind => Crossflow_Both_Mixed), 0.0, 0.0), "arrangement");
         Assert (Got (Crossflow_Both_Mixed_Correction_Factor (0.0, 0.7)) = 1.0, "both-mixed zero P");
         Bad (Crossflow_Both_Mixed_Correction_Factor (-0.1, 0.5), "p");
         Bad (Crossflow_Both_Mixed_Correction_Factor (Nan, 0.5), "p");
         Bad (Crossflow_Both_Mixed_Correction_Factor (0.5, -1.0), "r");
         Bad (Crossflow_Both_Mixed_Correction_Factor (0.9, 2.0));
         Bad (Ua_From_Temperatures ((Kind => Crossflow_Both_Mixed), Nan, 0.0, 0.0, 0.0, -1.0), "t_hot_in");
         Bad (Ua_From_Temperatures ((Kind => Crossflow_Both_Mixed), 100.0, 80.0, 20.0, 40.0, -1.0), "duty");
      end Properties;
   begin
      Replay_File ("../tests/fixtures/values", 0);
      Replay_File ("../tests/data/correction_any", 1);
      Replay_File ("../tests/data/mean_difference", 2);
      Both_Mixed_Replay;
      Properties;
   end Checks;
   procedure Single is new Checks (Float);
   procedure Double is new Checks (Long_Float);
begin
   Single; Double;
end Correction_Lmtd_Tests;
