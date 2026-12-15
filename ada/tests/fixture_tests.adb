with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Floats;
with Fixture_Support;
with Ricemath_Ht_Hx;

package body Fixture_Tests with SPARK_Mode => Off is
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
      --  Given both fixtures, when read, then counts equal the Go reader's counts.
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
      --  Given phase rows, when replayed, then O, X, errors, and P are checked.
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
   procedure Reader_Check is
      package Types is new Ricemath_Ht_Hx.Real_Types (Long_Float);
      package F is new Fixture_Support (Long_Float, Types);
      File : Ada.Text_IO.File_Type;
   begin
      for Bad in Boolean loop
         Ada.Text_IO.Create (File, Ada.Text_IO.Out_File);
         Ada.Text_IO.Put_Line (File, "# comment" & ASCII.CR);
         Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b" & ASCII.HT & "c" & ASCII.CR);
         Ada.Text_IO.Put_Line (File, (if Bad then "bad" else ASCII.HT & "-" & ASCII.HT));
         Ada.Text_IO.Reset (File, Ada.Text_IO.In_File);
         begin
            declare
               T : constant F.Table := F.Read (File);
            begin
            Assert (not Bad and Natural (T.Rows.Length) = 1, "bad row accepted");
            Assert (F.Get (T, T.Rows (1), "a") = "" and
                    F.Get (T, T.Rows (1), "c") = "", "empty fields");
            end;
         exception
            when E : F.Fixture_Error =>
               Assert (Bad and Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 3") > 0, "line diagnostic");
         end;
         Ada.Text_IO.Close (File);
      end loop;
   end Reader_Check;
   procedure Run is
   begin
      Float_Check;
      Long_Check;
      Reader_Check;
   end Run;
end Fixture_Tests;
