with AUnit.Assertions;
with AUnit.Simple_Test_Cases;
with Ada.Text_IO;
with Ricemath_Ht_Hx;
with Ricemath_Ht_Hx.Float_Types;
with Ricemath_Ht_Hx.Long_Float_Types;

package body Hx_Suite is

   use AUnit.Assertions;
   use Ricemath_Ht_Hx;

   type Case_Kind is (Version_Case, Error_Text_Case, Result_Case);

   type Hx_Case (Kind : Case_Kind) is new AUnit.Simple_Test_Cases.Test_Case with null record;

   overriding function Name (T : Hx_Case) return AUnit.Message_String;

   overriding procedure Run_Test (T : in out Hx_Case);

   overriding function Name (T : Hx_Case) return AUnit.Message_String is
   begin
      case T.Kind is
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
      use Ricemath_Ht_Hx.Float_Types;
      use Ricemath_Ht_Hx.Long_Float_Types;
      F : constant Ricemath_Ht_Hx.Float_Types.Result := Success (0.5);
      L : constant Ricemath_Ht_Hx.Long_Float_Types.Result := Success (0.5);
      B : constant Ricemath_Ht_Hx.Long_Float_Types.Result := Failure (No_Value_Error ("r"));
   begin
      Assert (F.Ok and then F.Value = 0.5, "Float result");
      Assert (L.Ok and then L.Value = 0.5, "Long_Float result");
      Assert (not B.Ok and then Message (B.Failure) = "no value: r", "failure result");
   end Check_Results;

   overriding procedure Run_Test (T : in out Hx_Case) is
   begin
      case T.Kind is
         when Version_Case    => Check_Version;
         when Error_Text_Case => Check_Error_Texts;
         when Result_Case     => Check_Results;
      end case;
   end Run_Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      for K in Case_Kind loop
         declare
            Item : constant AUnit.Simple_Test_Cases.Test_Case_Access := new Hx_Case (K);
         begin
            Result.Add_Test (Item);
         end;
      end loop;
      return Result;
   end Suite;

end Hx_Suite;
