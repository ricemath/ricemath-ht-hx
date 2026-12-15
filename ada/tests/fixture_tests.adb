with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Floats;
with Fixture_Support;
with Ricemath_Ht_Hx;
with Ricemath_Crossflow_Unmixed;
with Ricemath_Crossflow_Inverse;
with Ricemath_Flow_Inverse;
procedure Fixture_Tests with SPARK_Mode => Off is
   --  These tests compare floating values in both precisions.
   generic
      type Real is digits <>;
   procedure Checks;
   procedure Checks is
      package Math is new Ricemath_Floats (Real);
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package F is new Fixture_Support (Real, Types);
      use F;
      T : Table := Read ("../tests/fixtures/values" &
                        (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"));
      R : Report;
      Wrong : Boolean := False;
      function Phase (Variant : String; Args : Real_Array) return Types.Result is
         pragma Unreferenced (Variant);
      begin
         if Wrong then
            return Types.Success (0.5);
         elsif not Math.Is_Finite (Args (1)) or else Args (1) < 0.0 then
            return Types.Failure (Ricemath_Ht_Hx.Invalid ("ntu", "invalid"));
         end if;
         return Types.Success (-Math.Exp_M1 (-Args (1)));
      end Phase;
      procedure Replay_Phase is new Replay (Phase);
      procedure Reject_Replay (Name, Diagnostic : String) is
      begin
         Replay_Phase (T, Name, R);
         Assert (False, "bad replay accepted");
      exception
         when E : Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index (Ada.Exceptions.Exception_Message (E),
                                            Diagnostic) > 0, "replay diagnostic");
      end Reject_Replay;
      Small : constant Real := 2.0**(-30);
   begin
      Assert (Natural (T.Rows.Length) =
              (if Real'Machine_Mantissa = 24 then 3017 else 3107), "Go row count");
      Assert (Column (T, "function") = 1 and Column (T, "mono") = 14, "columns");
      Assert (Math.Sqrt (4.0) = 2.0 and Math.Sqrt (9.0) = 3.0, "Go sqrt");
      Assert (Math.Exp (0.0) = 1.0 and Math.Ln (1.0) = 0.0, "Go exp/log");
      Assert (Math.Exp_M1 (0.0) = 0.0 and Math.Ln_1p (0.0) = 0.0, "zero");
      Assert (abs (Math.Exp_M1 (Small) - Small) <= 2.0 * Small * Small, "small expm1");
      Assert (abs (Math.Ln_1p (Small) - Small) <= Small * Small, "small log1p");
      Assert (Math.To_F64 (Math.From_F64 (0.5)) = 0.5, "Go conversions");
      Assert (Math.Epsilon = 2.0**(1 - Real'Machine_Mantissa), "Go epsilon");
      Assert (Math.Abs_Value (-2.5) = 2.5 and Math.Is_Finite (0.0), "abs/finite");
      Assert (Math.Minimum (1.0, 2.0) = 1.0 and Math.Maximum (1.0, 2.0) = 2.0, "min/max");
      Assert (Math.Is_Nan (Number ("nan")) and not Math.Is_Finite (Number ("inf")), "special");
      Assert (Number ("-inf") < 0.0 and Number ("1.25") = 1.25, "scalar parser");
      Replay_Phase (T, "phase_change_effectiveness", R);
      Assert (R.Rows = 19 and R.Error_Rows > 0 and R.X_Rows > 0 and R.Mono_Steps > 0,
              "replay coverage");
      Reject_Replay ("missing_function", "no rows");
      T.Rows.Reverse_Elements;
      Reject_Replay ("phase_change_effectiveness", "P: not rising");
      Wrong := True;
      Reject_Replay ("phase_change_effectiveness", "failed rows:");
   end Checks;
   procedure Float_Check is new Checks (Float);
   procedure Long_Check is new Checks (Long_Float);
   generic
      type Real is digits <>;
   procedure Flow_Checks;
   procedure Flow_Checks is
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package U is new Ricemath_Crossflow_Unmixed (Real, Types);
      package I is new Ricemath_Crossflow_Inverse (Real, Types);
      package V is new Ricemath_Flow_Inverse (Real, Types);
      package Math is new Ricemath_Floats (Real);
      package F is new Fixture_Support (Real, Types);
      use Ricemath_Ht_Hx;
      type Id is (Unmixed, Inverse, Counter, Parallel, Phase, Approx);
      Current : Id := Unmixed;
      T : constant F.Table := F.Read ("../tests/fixtures/values" &
        (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"));
      R : F.Report;
      function Evaluate (Variant : String; Args : F.Real_Array) return Types.Result is
         pragma Unreferenced (Variant);
         A : constant Real := Args (1);
         B : constant Real := (if Args'Length > 1 then Args (2) else 0.0);
      begin
         case Current is
            when Unmixed => return U.Crossflow_Unmixed_Effectiveness (A, B);
            when Approx => return U.Crossflow_Unmixed_Effectiveness_Approx (A, B);
            when Inverse => return I.Crossflow_Unmixed_Ntu (A, B);
            when Counter => return V.Counterflow_Ntu (A, B);
            when Parallel => return V.Parallel_Flow_Ntu (A, B);
            when Phase => return V.Phase_Change_Ntu (A);
         end case;
      end Evaluate;
      procedure Replay is new F.Replay (Evaluate);
      procedure Replays is
         Small : constant Boolean := Real'Machine_Mantissa = 24;
         Counts : constant array (Unmixed .. Phase) of Natural :=
           [152, (if Small then 59 else 61), (if Small then 123 else 131),
            (if Small then 115 else 128), (if Small then 15 else 17)];
         Errors : constant array (Unmixed .. Phase) of Natural :=
           [8, 14, 17, (if Small then 29 else 26), 5];
      begin
         --  Given each generated row, replay both precisions and check coverage.
         for Kind in Unmixed .. Phase loop
            Current := Kind;
            case Kind is
               when Unmixed => Replay (T, "crossflow_unmixed_effectiveness", R);
               when Inverse => Replay (T, "crossflow_unmixed_ntu", R);
               when Counter => Replay (T, "counterflow_ntu", R);
               when Parallel => Replay (T, "parallel_flow_ntu", R);
               when Phase => Replay (T, "phase_change_ntu", R);
            end case;
            Assert (R.Rows = Counts (Kind) and R.Error_Rows = Errors (Kind), "row counts");
         end loop;
         Current := Approx;
         declare
            Data : constant F.Table := F.Read ("../tests/data/crossflow_approximation" &
              (if Small then "_f32.tsv" else ".tsv"));
            Count, Error_Count : Natural := 0;
         begin
            for Row of Data.Rows loop
               declare
                  Got : constant Types.Result := Evaluate ("", [F.Number (F.Get (Data, Row, "a1")),
                    F.Number (F.Get (Data, Row, "a2"))]);
                  Err : constant String := F.Get (Data, Row, "error");
                  O : constant Long_Float := (if Err = "-" then F.Oracle (F.Get (Data, Row, "o")) else 0.0);
                  X : constant Long_Float := (if Err = "-" then F.Oracle (F.Get (Data, Row, "x")) else 0.0);
                  K : constant Long_Float := F.Oracle (F.Get (Data, Row, "k"));
               begin
                  Count := Count + 1;
                  if Err = "-" then
                     Assert (Got.Ok, "approximation result");
                     Assert (abs (Long_Float (Got.Value) - O) <=
                       K * Long_Float (Math.Epsilon) * abs O, "approximation O");
                     Assert (abs (Long_Float (Got.Value) - X) <= 0.04, "approximation X");
                  else
                     Error_Count := Error_Count + 1;
                     Assert (not Got.Ok and then Got.Failure.Kind = Invalid_Input
                       and then "InvalidInput:" & Image (Got.Failure.Name) = Err,
                       "approximation error");
                  end if;
               end;
            end loop;
            Assert (Count = 68 and Error_Count = 2, "approximation row counts");
         end;
      end Replays;
      type Grid is array (Positive range <>) of Real;
      function Got (X : Types.Result) return Real is
      begin
         Assert (X.Ok, (if X.Ok then "value" else Message (X.Failure)));
         return X.Value;
      end Got;
      procedure Bad (X : Types.Result; Name : String := "") is
      begin
         Assert (not X.Ok, "expected error");
         if Name = "" then
            Assert (X.Failure.Kind = No_Value, "NoValue");
         else
            Assert (X.Failure.Kind = Invalid_Input and then
              Image (X.Failure.Name) = Name, "input order: " & Name);
         end if;
      end Bad;
      procedure Properties is
         E, N, A, B, Previous : Real := 0.0;
      begin
         for Cr of Grid'[0.2, 0.6, 1.0] loop
            for X of Grid'[0.1, 1.0, 4.0, 30.0] loop
               E := Got (U.Crossflow_Unmixed_Effectiveness (X, Cr));
               A := -Math.Exp_M1 (-(X * (1.0 + Cr))) / (1.0 + Cr);
               B := (if Cr = 1.0 then X / (1.0 + X) else
                 -Math.Exp_M1 (-(X * (1.0 - Cr))) /
                   ((1.0 - Cr) - Cr * Math.Exp_M1 (-(X * (1.0 - Cr)))));
               Assert (E >= A and E <= B, "parallel/counterflow bounds");
            end loop;
            E := Got (U.Crossflow_Unmixed_Effectiveness (1.0e-7, Cr));
            Assert (abs (E - 1.0e-7) <= 1.0e-13, "small NTU");
         end loop;
         for X of Grid'[0.0, 1.0e-7, 0.1, 1.0, 4.0, 30.0, 1.0e6] loop
            Assert (Got (U.Crossflow_Unmixed_Effectiveness (X, 0.0)) =
              -Math.Exp_M1 (-X), "phase limit");
         end loop;
         E := Got (U.Crossflow_Unmixed_Effectiveness (1.0e6, 1.0));
         Assert (E > 0.999 and E < 1.0, "large NTU");
         Bad (I.Crossflow_Unmixed_Ntu (E, 1.0));
         for Target of Grid'[0.1, 0.4, 0.7, 0.9] loop
            N := Got (I.Crossflow_Unmixed_Ntu (Target, 0.5));
            E := Got (U.Crossflow_Unmixed_Effectiveness (N, 0.5));
            Assert (N > Previous and abs (E - Target) <=
              16.0 * Math.Epsilon * Target, "inverse increasing and round trip");
            Previous := N;
         end loop;
         if Real'Machine_Mantissa > 24 then
         for Cr of Grid'[0.0, 0.3, 0.9, 1.0 - Real (1.0e-7), 1.0] loop
            for X of Grid'[1.0e-6, 0.4, 2.0, 7.0] loop
               A := Math.Exp_M1 (-(X * (1.0 - Cr)));
               E := (if Cr = 1.0 then X / (1.0 + X) else
                 -A / ((1.0 - Cr) - Cr * A));
               N := Got (V.Counterflow_Ntu (E, Cr));
               Assert (abs (N - X) <= Real'Max (1.0e-9, 256.0 * Math.Epsilon) * X,
                 "counter round trip");
               E := -Math.Exp_M1 (-(X * (1.0 + Cr))) / (1.0 + Cr);
               N := Got (V.Parallel_Flow_Ntu (E, Cr));
               Assert (abs (N - X) <= Real'Max (1.0e-9, 1.0e6 * Math.Epsilon) * X,
                 "parallel round trip");
               N := Got (V.Phase_Change_Ntu (-Math.Exp_M1 (-X)));
               Assert (abs (N - X) <= Real'Max (1.0e-9, 4096.0 * Math.Epsilon) * X,
                 "phase round trip");
            end loop;
         end loop;
         for Cr of Grid'[0.0, 0.3, 1.0] loop
            for X of Grid'[1.0e-6, 0.5, 4.0, 20.0] loop
               E := Got (U.Crossflow_Unmixed_Effectiveness (X, Cr));
               N := Got (I.Crossflow_Unmixed_Ntu (E, Cr));
               Assert (abs (N - X) <= Real'Max (1.0e-8, 1024.0 * Math.Epsilon) * X,
                 "unmixed round trip");
            end loop;
         end loop;
         end if;
      end Properties;
      procedure Limits is
         Nan : constant Real := F.Number ("nan");
      begin
         for Kind in Id loop
            Current := Kind;
            Bad (Evaluate ("", [Nan, Nan]),
              (if Kind in Unmixed | Approx then "ntu" else "effectiveness"));
            if Kind /= Phase then
               Bad (Evaluate ("", [0.0, Nan]), "cr");
               Bad (Evaluate ("", [1.0, Nan]), "cr");
               Assert (Got (Evaluate ("", [0.0, 0.7])) = 0.0, "zero");
            end if;
         end loop;
         Bad (U.Crossflow_Unmixed_Effectiveness (2.0e6, Nan), "ntu");
         Bad (U.Crossflow_Unmixed_Effectiveness (F.Number ("inf"), 0.0), "ntu");
         Bad (U.Crossflow_Unmixed_Effectiveness (0.0, -0.1), "cr");
         Bad (V.Counterflow_Ntu (1.0, 0.5));
         Bad (V.Parallel_Flow_Ntu (0.5, 1.0));
         Bad (V.Phase_Change_Ntu (1.0));
         Bad (I.Crossflow_Unmixed_Ntu (1.0, 0.0));
         Bad (I.Crossflow_Unmixed_Ntu (1.0, 0.5));
         Assert (Got (V.Counterflow_Ntu (0.5, 1.0)) = 1.0, "equal capacities");
         Assert (abs (Got (V.Counterflow_Ntu (0.6, 1.0 - Real (1.0e-12))) -
           Got (V.Counterflow_Ntu (0.6, 1.0))) < 1.0e-9 * 1.5, "continuity");
         for E of Grid'[1.0e-8, 0.3, 0.9] loop
            Assert (Got (V.Parallel_Flow_Ntu (E, 0.0)) = Got (V.Phase_Change_Ntu (E)),
              "parallel phase limit");
            Assert (abs (Got (V.Counterflow_Ntu (E, 0.0)) - Got (V.Phase_Change_Ntu (E)))
              <= 4.0 * Math.Epsilon * Got (V.Phase_Change_Ntu (E)), "counter phase limit");
         end loop;
      end Limits;
   begin
      Replays;
      Properties;
      Limits;
   end Flow_Checks;
   procedure Float_Flow is new Flow_Checks (Float);
   procedure Long_Flow is new Flow_Checks (Long_Float);
   procedure Reader_Check is
      package Types is new Ricemath_Ht_Hx.Real_Types (Long_Float);
      package F is new Fixture_Support (Long_Float, Types);
      File : Ada.Text_IO.File_Type;
      T : F.Table;
   begin
      for Bad in Boolean loop
         Ada.Text_IO.Create (File, Ada.Text_IO.Out_File);
         Ada.Text_IO.Put_Line (File, "# comment" & ASCII.CR);
         Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b" & ASCII.HT & "c" & ASCII.CR);
         Ada.Text_IO.Put_Line (File, (if Bad then "bad" else ASCII.HT & "-" & ASCII.HT));
         Ada.Text_IO.Reset (File, Ada.Text_IO.In_File);
         begin
            T := F.Read (File);
            Assert (not Bad and Natural (T.Rows.Length) = 1, "bad row accepted");
            Assert (F.Get (T, T.Rows (1), "a") = "" and
                    F.Get (T, T.Rows (1), "c") = "", "empty fields");
         exception
            when E : F.Fixture_Error =>
               Assert (Bad and Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 3") > 0, "line diagnostic");
         end;
         Ada.Text_IO.Close (File);
      end loop;
   end Reader_Check;
begin
   Float_Check;
   Long_Check;
   Reader_Check;
   Float_Flow;
   Long_Flow;
end Fixture_Tests;
