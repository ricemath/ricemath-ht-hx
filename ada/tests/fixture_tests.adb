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
      package U is new Ricemath_Crossflow_Unmixed (Real, Types);
      package I is new Ricemath_Crossflow_Inverse (Real, Types);
      package V is new Ricemath_Flow_Inverse (Real, Types);
      use Ricemath_Ht_Hx; use U; use I; use V;
      type Id is (Unmixed, Inverse, Counter, Parallel, Phase, Approx); Current : Id := Unmixed;
      function Evaluate (Variant : String; Args : F.Real_Array) return Types.Result is
         pragma Unreferenced (Variant);
         A : constant Real := Args (1); B : constant Real := (if Args'Length > 1 then Args (2) else 0.0);
      begin
         return (case Current is
            when Unmixed => Crossflow_Unmixed_Effectiveness (A, B),
            when Approx => Crossflow_Unmixed_Effectiveness_Approx (A, B),
            when Inverse => Crossflow_Unmixed_Ntu (A, B),
            when Counter => Counterflow_Ntu (A, B),
            when Parallel => Parallel_Flow_Ntu (A, B),
            when Phase => Phase_Change_Ntu (A));
      end Evaluate;
      procedure Replay is new F.Replay (Evaluate);
      procedure Replays is
         Small : constant Boolean := Real'Machine_Mantissa = 24;
         Counts : constant array (Id) of Natural :=
           [152, (if Small then 59 else 61), (if Small then 123 else 131),
            (if Small then 115 else 128), (if Small then 15 else 17), 68];
         Errors : constant array (Id) of Natural := [8, 14, 17, (if Small then 29 else 26), 5, 2];
         Data : F.Table := F.Read ("../tests/data/crossflow_approximation" & (if Small then "_f32.tsv" else ".tsv"));
      begin
         --  Fill absent optional columns in memory, then replay every generated row.
         for J in 1 .. 4 loop
            Data.Columns.Append ((if J = 1 then "mono" else "a" & Character'Val (49 + J)));
            for Row of Data.Rows loop
               Row.Fields.Append ("-");
            end loop;
         end loop;
         for Kind in Id loop
            Current := Kind;
            Replay ((if Kind = Approx then Data else T), (case Kind is
              when Unmixed => "crossflow_unmixed_effectiveness", when Approx => "crossflow_unmixed_effectiveness_approx",
              when Inverse => "crossflow_unmixed_ntu", when Counter => "counterflow_ntu",
              when Parallel => "parallel_flow_ntu", when Phase => "phase_change_ntu"), R);
            Assert (R.Rows = Counts (Kind) and R.Error_Rows = Errors (Kind), "row counts");
         end loop;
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
         Assert ((if Name = "" then X.Failure.Kind = No_Value else
           X.Failure.Kind = Invalid_Input and then Image (X.Failure.Name) = Name),
           "error kind and input order: " & Name);
      end Bad;
      function Forward (Kind : Id; X, Cr : Real) return Real is
         A : constant Real := Math.Exp_M1 (-(X * (1.0 - Cr)));
      begin
         return (case Kind is
           when Counter => (if Cr = 1.0 then X / (1.0 + X) else
             -A / ((1.0 - Cr) - Cr * A)),
           when Parallel => -Math.Exp_M1 (-(X * (1.0 + Cr))) / (1.0 + Cr),
           when Phase => -Math.Exp_M1 (-X),
           when others => Got (Crossflow_Unmixed_Effectiveness (X, Cr)));
      end Forward;
      procedure Properties is
         E, N, A, B, Previous : Real := 0.0;
      begin
         for Cr of Grid'[0.2, 0.6, 1.0] loop
            for X of Grid'[0.1, 1.0, 4.0, 30.0] loop
               E := Got (Crossflow_Unmixed_Effectiveness (X, Cr));
               A := Forward (Parallel, X, Cr);
               B := Forward (Counter, X, Cr);
               Assert (E >= A and E <= B, "parallel/counterflow bounds");
            end loop;
            E := Got (Crossflow_Unmixed_Effectiveness (1.0e-7, Cr));
            Assert (abs (E - 1.0e-7) <= 1.0e-13, "small NTU");
         end loop;
         for X of Grid'[0.0, 1.0e-7, 0.1, 1.0, 4.0, 30.0, 1.0e6] loop
            Assert (Got (Crossflow_Unmixed_Effectiveness (X, 0.0)) = -Math.Exp_M1 (-X), "phase limit");
         end loop;
         E := Got (Crossflow_Unmixed_Effectiveness (1.0e6, 1.0)); Assert (E > 0.999 and E < 1.0, "large NTU");
         Bad (Crossflow_Unmixed_Ntu (E, 1.0));
         for Target of Grid'[0.1, 0.4, 0.7, 0.9] loop
            N := Got (Crossflow_Unmixed_Ntu (Target, 0.5));
            E := Got (Crossflow_Unmixed_Effectiveness (N, 0.5));
            Assert (N > Previous and abs (E - Target) <= 16.0 * Math.Epsilon * Target, "inverse increasing and round trip");
            Previous := N;
         end loop;
         if Real'Machine_Mantissa > 24 then
            --  The union of the Rust round-trip grids covers all four inverses.
            for Cr of Grid'[0.0, 0.3, 0.9, 1.0 - Real (1.0e-7), 1.0] loop
               for X of Grid'[1.0e-6, 0.4, 0.5, 2.0, 4.0, 7.0, 20.0] loop
                  for Kind in Inverse .. Phase loop
                     exit when Kind /= Inverse and then X > 7.0;
                     Current := Kind; N := Got (Evaluate ("", [Forward (Kind, X, Cr), Cr]));
                     Assert (abs (N - X) <= (if Kind = Inverse then 1.0e-8 else 1.0e-9) * X,
                       "round trip " & Kind'Image & X'Image & Cr'Image);
                  end loop;
               end loop;
            end loop;
         end if;
      end Properties;
      procedure Limits is
         Nan : constant Real := F.Number ("nan");
      begin
         for Kind in Id loop
            Current := Kind; Bad (Evaluate ("", [Nan, Nan]),
              (if Kind in Unmixed | Approx then "ntu" else "effectiveness"));
            if Kind /= Phase then
               Bad (Evaluate ("", [0.0, Nan]), "cr");
               Bad (Evaluate ("", [1.0, Nan]), "cr");
               Assert (Got (Evaluate ("", [0.0, 0.7])) = 0.0, "zero");
            end if;
         end loop;
         Bad (Crossflow_Unmixed_Effectiveness (2.0e6, Nan), "ntu");
         Bad (Crossflow_Unmixed_Effectiveness (F.Number ("inf"), 0.0), "ntu");
         Bad (Crossflow_Unmixed_Effectiveness (0.0, -0.1), "cr");
         Bad (Counterflow_Ntu (1.0, 0.5)); Bad (Parallel_Flow_Ntu (0.5, 1.0));
         Bad (Phase_Change_Ntu (1.0)); Bad (Crossflow_Unmixed_Ntu (1.0, 0.0)); Bad (Crossflow_Unmixed_Ntu (1.0, 0.5));
         Assert (Got (Counterflow_Ntu (0.5, 1.0)) = 1.0, "equal capacities");
         Assert (abs (Got (Counterflow_Ntu (0.6, 1.0 - Real (1.0e-12))) -
           Got (Counterflow_Ntu (0.6, 1.0))) < 1.0e-9 * 1.5, "continuity");
         for E of Grid'[1.0e-8, 0.3, 0.9] loop
            Assert (Got (Parallel_Flow_Ntu (E, 0.0)) = Got (Phase_Change_Ntu (E)), "parallel phase limit");
            Assert (abs (Got (Counterflow_Ntu (E, 0.0)) - Got (Phase_Change_Ntu (E)))
              <= 4.0 * Math.Epsilon * Got (Phase_Change_Ntu (E)), "counter phase limit");
         end loop;
      end Limits;
      --  Given all generated approximation rows, when evaluated in this precision,
      --  then the estimate stays within 0.04 of the exact series (Rust route X).
      procedure Approximation_Properties is
         Data : constant F.Table := F.Read
           ("../tests/data/crossflow_approximation" &
            (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"));
         package Long_Types is new Ricemath_Ht_Hx.Real_Types (Long_Float);
         package Long_U is new Ricemath_Crossflow_Unmixed (Long_Float, Long_Types);
         E : Real;
      begin
         for Row of Data.Rows loop
            if F.Get (Data, Row, "error") = "-" then
               E := Got (Crossflow_Unmixed_Effectiveness_Approx
                 (F.Number (F.Get (Data, Row, "a1")),
                  F.Number (F.Get (Data, Row, "a2"))));
               Assert (abs (Long_Float (E) - F.Oracle (F.Get (Data, Row, "x")))
                 <= 0.04, "approximation error against exact series");
               Assert (E >= 0.0 and E <= 1.0, "approximation range");
               declare
                  N : constant Real := F.Number (F.Get (Data, Row, "a1"));
                  C : constant Real := F.Number (F.Get (Data, Row, "a2"));
                  Wide_E : constant Long_Types.Result :=
                    Long_U.Crossflow_Unmixed_Effectiveness_Approx
                      (Long_Float (N), Long_Float (C));
               begin
                  Assert (Wide_E.Ok and then
                    abs (Long_Float (E) - Wide_E.Value) <= 1.0e-5,
                    "approximation precision agreement");
               end;
            end if;
         end loop;
         Assert (Got (Crossflow_Unmixed_Effectiveness_Approx (2.0e6, 0.0)) = 1.0,
           "approximation has no NTU cap");
      end Approximation_Properties;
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
      T.Rows.Reverse_Elements;
      Replays; Properties; Limits; Approximation_Properties;
   end Checks;
   procedure Float_Check is new Checks (Float);
   procedure Long_Check is new Checks (Long_Float);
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
end Fixture_Tests;
