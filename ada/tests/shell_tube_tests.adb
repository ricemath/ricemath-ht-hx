with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Support;
with Ricemath_Floats;
with Ricemath_Ht_Hx;
with Ricemath_Shell_Tube;
procedure Shell_Tube_Tests with SPARK_Mode => Off is
   --  Floating arithmetic checks the fixture bounds in each precision.
   generic type Real is digits <>;
   package Checks is
      procedure Run;
   end Checks;
   package body Checks is
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package Math is new Ricemath_Floats (Real);
      package F is new Fixture_Support (Real, Types);
      package S is new Ricemath_Shell_Tube (Real, Types);
      use Ricemath_Ht_Hx; use S;
      N : S.Count := 1;
      function Got (X : Types.Result) return Real is
      begin
         Assert (X.Ok, (if X.Ok then "value" else Message (X.Failure))); return X.Value;
      end Got;
      procedure Bad (X : Types.Result; Name : String := "") is
      begin
         Assert (not X.Ok, "expected error");
         Assert ((if Name = "" then X.Failure.Kind = No_Value else
           X.Failure.Kind = Invalid_Input and then Image (X.Failure.Name) = Name), "error field");
      end Bad;
      procedure Close (X, Y : Real) is
      begin
         Assert (abs (X - Y) <= 256.0 * Real'Model_Epsilon * abs Y, "round trip");
      end Close;
      function Evaluate (Name : String; A : F.Real_Array) return Types.Result is
      begin
         if Name = "shell_tube_effectiveness" then return Shell_Tube_Effectiveness (A (1), A (2), N);
         elsif Name = "shell_tube_ntu" then return Shell_Tube_Ntu (A (1), A (2), N);
         elsif Name = "series_counterflow_effectiveness" then return Series_Counterflow_Effectiveness (A (1), A (2), N);
         elsif Name = "series_counterflow_unit_effectiveness" then return Series_Counterflow_Unit_Effectiveness (A (1), A (2), N);
         elsif Name = "series_parallel_effectiveness" then return Series_Parallel_Effectiveness (A (1), A (2), N);
         else return Series_Parallel_Unit_Effectiveness (A (1), A (2), N); end if;
      end Evaluate;
      procedure Replay is new F.Replay (Evaluate);
      procedure Replay_File (Path : String; Series : Boolean) is
         Suffix : constant String := (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
         Data : F.Table := F.Read (Path & Suffix);
         One : F.Table;
         Report : F.Report;
         Count, Errors : Natural := 0;
      begin
         if Series then Data.Columns.Append ("variant"); Data.Columns.Append ("mono"); end if;
         One.Columns := Data.Columns;
         for Row of Data.Rows loop
            declare Name : constant String := F.Get (Data, Row, "function"); begin
               if Series or else Name in "shell_tube_effectiveness" | "shell_tube_ntu" then
                  N := S.Count'Value (F.Get (Data, Row, (if Series then "a3" else "variant")));
                  if Series then Row.Fields.Append (Name); Row.Fields.Append ("-");
                  else Row.Fields.Replace_Element (F.Column (Data, "variant"), Name); end if;
                  One.Rows.Clear; One.Rows.Append (Row); Replay (One, Name, Report);
                  Count := Count + Report.Rows; Errors := Errors + Report.Error_Rows;
               end if;
            end;
         end loop;
         Assert (Count = (if Series then 788 elsif Real'Machine_Mantissa = 24 then 793 else 832), "all rows");
         if not Series then Assert (Errors = (if Real'Machine_Mantissa = 24 then 71 else 67), "error rows"); end if;
      end Replay_File;
      type Reals is array (Positive range <>) of Real;
      type Counts is array (Positive range <>) of S.Count;
      procedure Properties is
         E, U, Total, Parallel, Counter, D, W : Real;
      begin
      for Shells of Counts'[1, 2, 3, 4, 8, 32] loop
         for Cr of Reals'[0.0, 0.5, Real (1.0 - 2.0**(-20)), 1.0] loop
            for Nt of Reals'[1.0e-6, 0.1, 1.0, 3.0] loop
               E := Got (Shell_Tube_Effectiveness (Nt, Cr, 1));
               Close (Got (Series_Counterflow_Effectiveness (E, Cr, Shells)),
                 Got (Shell_Tube_Effectiveness (Real (Shells) * Nt, Cr, Shells)));
               Close (Got (Shell_Tube_Ntu (Got (Shell_Tube_Effectiveness (Nt, Cr, Shells)), Cr, Shells)), Nt);
               D := 1.0 - Cr; W := Math.Exp_M1 (-(Nt * D));
               Total := (if D = 0.0 then Nt / (1.0 + Nt) else -W / (D - Cr * W));
               W := Math.Exp_M1 (-(Nt / Real (Shells) * D));
               U := (if D = 0.0 then (Nt / Real (Shells)) / (1.0 + Nt / Real (Shells)) else -W / (D - Cr * W));
               E := Got (Series_Counterflow_Effectiveness (U, Cr, Shells)); Close (E, Total);
               Close (Got (Series_Counterflow_Unit_Effectiveness (E, Cr, Shells)), U);
               U := -Math.Exp_M1 (-(Nt / Real (Shells) * (1.0 + Cr))) / (1.0 + Cr);
               E := Got (Series_Parallel_Effectiveness (U, Cr, Shells));
               Close (E, -Math.Exp_M1 (-(Nt * (1.0 + Cr))) / (1.0 + Cr));
               Close (Got (Series_Parallel_Unit_Effectiveness (E, Cr, Shells)), U);
            end loop;
         end loop;
      end loop;
      for Cr of Reals'[0.25, 0.75, 1.0] loop
         for Nt of Reals'[0.3, 1.5, 6.0] loop
            Parallel := -Math.Exp_M1 (-(Nt * (1.0 + Cr))) / (1.0 + Cr);
            D := 1.0 - Cr; W := Math.Exp_M1 (-(Nt * D));
            Counter := (if D = 0.0 then Nt / (1.0 + Nt) else -W / (D - Cr * W));
            E := Got (Shell_Tube_Effectiveness (Nt, Cr, 1));
            Total := Got (Shell_Tube_Effectiveness (Nt, Cr, 4));
            Assert (Parallel <= E and E <= Total and Total <= Counter, "flow bounds");
         end loop;
      end loop;
      for Shells of Counts'[1, 2, 4] loop
         for Nt of Reals'[0.0, 1.0e-8, 0.3, 1.5, 6.0, 100.0] loop
            Assert (Got (Shell_Tube_Effectiveness (Nt, 0.0, Shells)) = -Math.Exp_M1 (-Nt), "cr zero");
         end loop;
      end loop;
      end Properties;
      procedure Limits is
         W, E, Total : Real;
      begin
      Bad (Shell_Tube_Effectiveness (-1.0, 2.0, 0), "ntu");
      Bad (Shell_Tube_Effectiveness (0.0, 2.0, 0), "cr");
      Bad (Shell_Tube_Effectiveness (1.0, 0.5, 0), "shell_passes");
      Bad (Shell_Tube_Ntu (-1.0, 2.0, 0), "effectiveness");
      Bad (Shell_Tube_Ntu (1.0, 2.0, 0), "cr");
      Bad (Shell_Tube_Ntu (0.0, 0.5, 0), "shell_passes");
      Bad (Shell_Tube_Ntu (0.99, 1.0, 1)); Bad (Shell_Tube_Ntu (1.0, 0.0, 4));
      Assert (Got (Shell_Tube_Effectiveness (1.0e6, 0.01, 1000)) = 1.0, "overflow limit");
      Assert (Got (Series_Counterflow_Effectiveness (0.0, 1.0, S.Count'Last)) = 0.0, "zero cf");
      Assert (Got (Series_Counterflow_Unit_Effectiveness (0.0, 1.0, S.Count'Last)) = 0.0, "zero inverse cf");
      Assert (Got (Series_Counterflow_Effectiveness (1.0, 1.0, S.Count'Last)) = 1.0, "one cf");
      Assert (Got (Series_Counterflow_Unit_Effectiveness (1.0, 1.0, S.Count'Last)) = 1.0, "one inverse cf");
      Assert (Got (Series_Parallel_Effectiveness (0.0, 1.0, S.Count'Last)) = 0.0, "zero pf");
      Assert (Got (Series_Parallel_Unit_Effectiveness (0.0, 1.0, S.Count'Last)) = 0.0, "zero inverse pf");
      for Shells in S.Count range 2 .. 8 loop
         W := Real (Long_Float (Shells)) * Math.Sqrt (2.0); E := W / (W + 1.0);
         Total := Got (Shell_Tube_Effectiveness (1.0e6, 1.0, Shells));
         Assert (abs (Total - E) <= 8.0 * Real'Model_Epsilon, "cr one supremum");
         Bad (Shell_Tube_Ntu (Total, 1.0, Shells));
      end loop;
      for Cr of Reals'[0.0, 0.5, 1.0] loop
         Bad (Series_Parallel_Effectiveness (1.0 / (1.0 + Cr), Cr, 1));
         Bad (Series_Parallel_Unit_Effectiveness (1.0 / (1.0 + Cr), Cr, 1));
      end loop;
      end Limits;
      procedure Run is
      begin
         --  Given both fixture files, when replayed, then O/X bounds and error names hold.
         Replay_File ("../tests/fixtures/values", False);
         Replay_File ("../tests/data/series_units", True);
         Properties; Limits;
      end Run;
   end Checks;
   package F32 is new Checks (Float);
   package F64 is new Checks (Long_Float);
begin
   F64.Run; F32.Run;
end Shell_Tube_Tests;
