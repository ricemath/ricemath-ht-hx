with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Simple_Test_Cases;
with AUnit.Test_Suites;
with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Ht_Hx;
with Fixture_Tests;
with Crossflow_Mixed_Tests;
with Correction_Lmtd_Tests;
with Shell_Tube_Tests;
with Flow_Rating_Tests;
with Docs_Tests;
with Uncertain_Tests;
with Plain_Ports_Tests;
with Measured_Forms_Tests;

procedure Test_Runner is
   package FT is new Ricemath_Ht_Hx.Real_Types (Float);
   package LT is new Ricemath_Ht_Hx.Real_Types (Long_Float);

   use AUnit.Assertions;
   use Ricemath_Ht_Hx;

   type Case_Kind is (Version_Case, Error_Text_Case, Result_Case, Fixture_Case, Correction_Lmtd_Case, Shell_Tube_Case, Flow_Rating_Case, Docs_Case, Uncertain_Case, Plain_Ports_Case, Forms_Case);

   type Hx_Case (Kind : Case_Kind) is new AUnit.Simple_Test_Cases.Test_Case with null record;

   overriding function Name (T : Hx_Case) return AUnit.Message_String;

   overriding procedure Run_Test (T : in out Hx_Case);

   overriding function Name (T : Hx_Case) return AUnit.Message_String is
   begin
      case T.Kind is
         when Plain_Ports_Case => return AUnit.Format ("Plain ports of the shell, rating and correction functions");
         when Docs_Case => return AUnit.Format ("Ada page, example and Alire fields");
         when Forms_Case => return AUnit.Format ("Measured forms of the other functions");
         when Uncertain_Case => return AUnit.Format ("Measured overloads of the flow functions");
         when Flow_Rating_Case => return AUnit.Format ("Flow and rating replay and properties");
         when Shell_Tube_Case => return AUnit.Format ("Shell and series replay and properties");
         when Correction_Lmtd_Case => return AUnit.Format ("Correction and LMTD replay and properties");
         when Fixture_Case    => return AUnit.Format ("Fixture reader, floats, and replay");
         when Version_Case    => return AUnit.Format ("Version equals Cargo.toml");
         when Error_Text_Case => return AUnit.Format ("Error texts equal the Rust Display texts");
         when Result_Case     => return AUnit.Format ("Results for Float and Long_Float");
      end case;
   end Name;

   --  The version line of Cargo.toml, without the quotes. The tests run in the folder ada/.
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 11 and then Line (Line'First .. Line'First + 9) = "version = " then
               Ada.Text_IO.Close (File);
               return Line (Line'First + 11 .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Check_Version is
   begin
      Assert (Version = Cargo_Version, "Version is " & Version & ", Cargo.toml has " & Cargo_Version);
   end Check_Version;

   procedure Check_Error_Texts is
   begin
      Assert
        (Message (Invalid ("ntu", "x")) = "invalid input ntu: x", "invalid input text");
      Assert (Message (No_Value_Error ("r")) = "no value: r", "no value text");
      Assert (Message (No_Convergence_Error ("r")) = "no convergence: r", "no convergence text");
      Assert
        (Message
           (Invalid ("cr", "must be finite, at least 0 and at most 1"))
         = "invalid input cr: must be finite, at least 0 and at most 1",
         "cr text");
   end Check_Error_Texts;

   procedure Check_Results is
      F : constant FT.Result := FT.Success (0.5);
      L : constant LT.Result := LT.Success (0.5);
      B : constant LT.Result := LT.Failure (No_Value_Error ("r"));
   begin
      Assert (F.Ok and then F.Value = 0.5, "Float result");
      Assert (L.Ok and then L.Value = 0.5, "Long_Float result");
      Assert (not B.Ok and then Message (B.Failure) = "no value: r", "failure result");
   end Check_Results;

   overriding procedure Run_Test (T : in out Hx_Case) is
   begin
      case T.Kind is
         when Fixture_Case    => Fixture_Tests; Crossflow_Mixed_Tests;
         when Correction_Lmtd_Case => Correction_Lmtd_Tests;
         when Shell_Tube_Case => Shell_Tube_Tests;
         when Plain_Ports_Case => Plain_Ports_Tests;
         when Flow_Rating_Case => Flow_Rating_Tests.Run;
         when Docs_Case => Docs_Tests.Run;
         when Uncertain_Case => Uncertain_Tests;
         when Forms_Case => Measured_Forms_Tests;
         when Version_Case    => Check_Version;
         when Error_Text_Case => Check_Error_Texts;
         when Result_Case     => Check_Results;
      end case;
   end Run_Test;

   --  The cases are aliased locals: the suite holds access values to them for the whole run.
   Version_Item : aliased Hx_Case (Version_Case);
   Text_Item    : aliased Hx_Case (Error_Text_Case);
   Result_Item  : aliased Hx_Case (Result_Case);
   Fixture_Item : aliased Hx_Case (Fixture_Case);
   Correction_Item : aliased Hx_Case (Correction_Lmtd_Case);
   Shell_Item : aliased Hx_Case (Shell_Tube_Case);
   Flow_Rating_Item : aliased Hx_Case (Flow_Rating_Case);
   Docs_Item : aliased Hx_Case (Docs_Case);
   Uncertain_Item : aliased Hx_Case (Uncertain_Case);
   Plain_Item : aliased Hx_Case (Plain_Ports_Case);
   Forms_Item : aliased Hx_Case (Forms_Case);
   The_Suite    : aliased AUnit.Test_Suites.Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      The_Suite.Add_Test (Version_Item'Unrestricted_Access);
      The_Suite.Add_Test (Text_Item'Unrestricted_Access);
      The_Suite.Add_Test (Result_Item'Unrestricted_Access);
      The_Suite.Add_Test (Fixture_Item'Unrestricted_Access);
      The_Suite.Add_Test (Correction_Item'Unrestricted_Access);
      The_Suite.Add_Test (Shell_Item'Unrestricted_Access);
      The_Suite.Add_Test (Flow_Rating_Item'Unrestricted_Access);
      The_Suite.Add_Test (Docs_Item'Unrestricted_Access);
      The_Suite.Add_Test (Uncertain_Item'Unrestricted_Access);
      The_Suite.Add_Test (Plain_Item'Unrestricted_Access);
      The_Suite.Add_Test (Forms_Item'Unrestricted_Access);
      return The_Suite'Unchecked_Access;
   end Suite;

   use type AUnit.Status;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
begin
   Status := Run (Reporter);
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
