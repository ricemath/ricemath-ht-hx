with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Floats;
with Fixture_Support;
with Ricemath_Ht_Hx;

package body Fixture_Tests
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   generic
      type Real is digits <>;
   procedure Float_Checks;
   procedure Float_Checks is
      package Math is new Ricemath_Floats (Real);
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package Fixtures is new Fixture_Support (Real, Types);
      use Fixtures;
      Small : constant Real := 2.0**(-30);
   begin
      Assert
        (Math.Sqrt (4.0) = 2.0 and Math.Sqrt (9.0) = 3.0, "Go sqrt values");
      Assert
        (Math.Exp (0.0) = 1.0 and Math.Ln (1.0) = 0.0, "Go exp/log values");
      Assert (Math.Exp_M1 (0.0) = 0.0 and Math.Ln_1p (0.0) = 0.0, "zero");
      Assert
        (abs (Math.Exp_M1 (Small) - Small) <= 2.0 * Small * Small,
         "small expm1");
      Assert
        (abs (Math.Ln_1p (Small) - Small) <= Small * Small, "small log1p");
      Assert (Math.Abs_Value (-2.5) = 2.5, "absolute value");
      Assert (Math.To_F64 (Math.From_F64 (0.5)) = 0.5, "Go conversions");
      Assert
        (Math.From_F64 (0.1) = Real (Long_Float'(0.1)), "rounded conversion");
      Assert (Math.Epsilon = 2.0**(1 - Real'Machine_Mantissa), "Go epsilon");
      Assert (Math.Abs_Value (-0.0) = 0.0 and Math.Is_Finite (0.0), "zero");
      Assert
        (Real'Copy_Sign (1.0, Math.Minimum (0.0, -0.0)) < 0.0,
         "min zero sign");
      Assert
        (Real'Copy_Sign (1.0, Math.Maximum (0.0, -0.0)) < 0.0,
         "max zero sign");
      Assert
        (Math.Minimum (1.0, 2.0) = 1.0 and Math.Maximum (1.0, 2.0) = 2.0,
         "selection");
      Assert (Math.Is_Nan (Number ("nan")), "NaN parser");
      Assert (not Math.Is_Finite (Number ("inf")), "infinity parser");
      Assert
        (Number ("-inf") < 0.0 and Number ("1.25") = 1.25, "scalar parser");
      Assert (Math.Minimum (Number ("nan"), 2.0) = 2.0, "NaN minimum");
      Assert (Math.Is_Nan (Math.Maximum (2.0, Number ("nan"))), "NaN maximum");
   end Float_Checks;
   generic
      type Real is digits <>;
   package Precision_Checks is
      procedure Run;
   end Precision_Checks;

   package body Precision_Checks is
      package Math is new Ricemath_Floats (Real);
      package Types is new Ricemath_Ht_Hx.Real_Types (Real);
      package Fixtures is new Fixture_Support (Real, Types);
      use Fixtures;
      procedure Check_Math is new Float_Checks (Real);
      function Phase (Variant : String; Args : Real_Array) return Types.Result
      is
         pragma Unreferenced (Variant);
      begin
         if not Math.Is_Finite (Args (1)) or else Args (1) < 0.0 then
            return Types.Failure (Ricemath_Ht_Hx.Invalid ("ntu", "invalid"));
         end if;
         return Types.Success (-Math.Exp_M1 (-Args (1)));
      end Phase;
      procedure Replay_Phase is new Replay (Phase);
      function Inverse
        (Variant : String; Args : Real_Array) return Types.Result
      is
         pragma Unreferenced (Variant);
         use Ricemath_Ht_Hx;
      begin
         if not Math.Is_Finite (Args (1))
           or else Args (1) < 0.0
           or else Args (1) > 1.0
         then
            return Types.Failure (Invalid ("effectiveness", "invalid"));
         elsif Args (1) = 1.0 then
            return Types.Failure (No_Value_Error ("limit"));
         end if;
         return Types.Success (-Math.Ln_1p (-Args (1)));
      end Inverse;
      procedure Replay_Inverse is new Replay (Inverse);
      function Wrong (Variant : String; Args : Real_Array) return Types.Result
      is
         Got : constant Types.Result := Phase (Variant, Args);
      begin
         if Got.Ok then
            return Types.Success (Got.Value + 0.01);
         end if;
         return Types.Success (0.0);
      end Wrong;
      procedure Replay_Wrong is new Replay (Wrong);
      procedure Check_Descending (T : Table) is
         Backwards : Table := T;
         R         : Report;
      begin
         Backwards.Rows.Reverse_Elements;
         Replay_Phase (Backwards, "phase_change_effectiveness", R);
         Assert (False, "falling values accepted");
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "P: not rising")
               > 0,
               "monotonic rejection");
      end Check_Descending;
      R         : Report;
      File_Name : constant String :=
        (if Real'Machine_Mantissa = 24
         then "values_f32.tsv"
         else "values.tsv");
      T         : constant Table := Read ("../tests/fixtures/" & File_Name);
      procedure Run is
      begin
         --  Given each fixture, reading preserves the Go reader's row counts and columns.
         Assert
           (Natural (T.Rows.Length)
            = (if Real'Machine_Mantissa = 24 then 3017 else 3107),
            "Go row count");
         Assert
           (Column (T, "function") = 1 and Column (T, "mono") = 14, "columns");
         Check_Math;
         --  Given phase-change rows, replay checks O, X, errors, and monotonicity.
         Replay_Phase (T, "phase_change_effectiveness", R);
         Assert
           (R.Rows = 19 and R.X_Rows > 0 and R.Mono_Steps > 0,
            "replay coverage");
         Replay_Inverse (T, "phase_change_ntu", R);
         Assert
           (R.Rows = (if Real'Machine_Mantissa = 24 then 15 else 17),
            "inverse replay");
         Check_Descending (T);
         --  Given incorrect results or a missing function, replay must reject the run.
         begin
            Replay_Wrong (T, "phase_change_effectiveness", R);
            Assert (False, "wrong results accepted");
         exception
            when E : Fixture_Error =>
               Assert
                 (Ada.Strings.Fixed.Index
                    (Ada.Exceptions.Exception_Message (E), "failed rows:")
                  > 0,
                  "failure diagnostic");
         end;
         begin
            Replay_Phase (T, "missing_function", R);
            Assert (False, "missing function accepted");
         exception
            when Fixture_Error =>
               null;
         end;
      end Run;
   end Precision_Checks;
   package Float_Check is new Precision_Checks (Float);
   package Long_Check is new Precision_Checks (Long_Float);

   procedure Check_Reader is
      package Types is new Ricemath_Ht_Hx.Real_Types (Long_Float);
      package Fixtures is new Fixture_Support (Long_Float, Types);
      F : Ada.Text_IO.File_Type;
      procedure Reject (Text, Diagnostic : String) is
      begin
         Ada.Text_IO.Create (F, Ada.Text_IO.Out_File);
         Ada.Text_IO.Put_Line (F, Text);
         Ada.Text_IO.Reset (F, Ada.Text_IO.In_File);
         begin
            declare
               T : constant Fixtures.Table := Fixtures.Read (F);
            begin
               Assert (T.Rows.Is_Empty, "bad input accepted");
               Assert (False, "bad input accepted");
            end;
         exception
            when E : Fixtures.Fixture_Error =>
               Assert
                 (Ada.Strings.Fixed.Index
                    (Ada.Exceptions.Exception_Message (E), Diagnostic)
                  > 0,
                  "missing diagnostic: " & Diagnostic);
         end;
         Ada.Text_IO.Close (F);
      end Reject;
   begin
      --  Given malformed rows, reading reports their physical line number.
      Reject
        ("# comment" & ASCII.LF & "a" & ASCII.HT & "b" & ASCII.LF & "1",
         "line 3");
      Reject
        ("a"
         & ASCII.HT
         & "b"
         & ASCII.LF
         & "1"
         & ASCII.HT
         & "2"
         & ASCII.HT
         & "3",
         "line 2");
      Reject ("# comment", "no header");
      --  Given CRLF and empty fields, reading preserves the columns and cell text.
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File);
      Ada.Text_IO.Put_Line
        (F, "a" & ASCII.HT & "b" & ASCII.HT & "c" & ASCII.CR);
      Ada.Text_IO.Put_Line (F, "# ignored" & ASCII.CR);
      Ada.Text_IO.Put_Line (F, ASCII.HT & "-" & ASCII.HT & ASCII.CR);
      Ada.Text_IO.Reset (F, Ada.Text_IO.In_File);
      declare
         T : constant Fixtures.Table := Fixtures.Read (F);
         R : constant Fixtures.Row := T.Rows (1);
      begin
         Assert (Natural (T.Rows.Length) = 1, "comment handling");
         Assert
           (Fixtures.Get (T, R, "a") = ""
            and Fixtures.Get (T, R, "b") = "-"
            and Fixtures.Get (T, R, "c") = "",
            "empty field preservation");
      end;
      Ada.Text_IO.Close (F);
      begin
         Assert (Fixtures.Number ("bad") = 0.0, "bad scalar");
         Assert (False, "bad scalar accepted");
      exception
         when Fixtures.Fixture_Error =>
            null;
      end;
   end Check_Reader;

   procedure Run is
   begin
      Float_Check.Run;
      Long_Check.Run;
      Check_Reader;
   end Run;
end Fixture_Tests;
