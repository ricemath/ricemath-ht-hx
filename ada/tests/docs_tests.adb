with AUnit.Assertions; use AUnit.Assertions;
with Ada.Characters.Handling;
with Ada.Containers.Vectors;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Hx_Example;

package body Docs_Tests is

   package Line_Vectors is new Ada.Containers.Vectors (Positive, Unbounded_String);
   subtype Lines is Line_Vectors.Vector;

   Doc_Path     : constant String := "../docs/ada.md";
   Example_Path : constant String := "examples/hx_example.adb";
   Fence        : constant String := "```";

   --  Each public function: its unit file and its name.
   type Entry_Type is record
      File : access constant String;
      Name : access constant String;
   end record;

   function Read_Lines (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (To_Unbounded_String (Ada.Text_IO.Get_Line (File)));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   --  The lines of the fenced block that follows the marker line.
   function Block_After (Doc : Lines; Marker : String) return Lines is
      Result  : Lines;
      Inside  : Boolean := False;
      Found   : Boolean := False;
   begin
      for Line of Doc loop
         if Inside then
            exit when To_String (Line)'Length >= 3
              and then To_String (Line) (1 .. 3) = Fence;
            Result.Append (Line);
         elsif Found then
            Inside := True;
         elsif To_String (Line) = Marker then
            Found := True;
         end if;
      end loop;
      Assert (Found, "docs/ada.md has no marker " & Marker);
      return Result;
   end Block_After;

   --  Fail with the name and number of the first line that differs.
   procedure Compare (What : String; Expected, Actual : Lines) is
   begin
      for I in 1 .. Natural'Max (Natural (Expected.Length), Natural (Actual.Length)) loop
         declare
            E : constant String :=
              (if I <= Natural (Expected.Length) then To_String (Expected (I)) else "<end>");
            A : constant String :=
              (if I <= Natural (Actual.Length) then To_String (Actual (I)) else "<end>");
         begin
            Assert
              (E = A,
               What & " line" & Natural'Image (I) & " differs. docs/ada.md: [" & E
               & "] actual: [" & A & "]");
         end;
      end loop;
   end Compare;

   function Split (Text : String) return Lines is
      Result : Lines;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            Result.Append (To_Unbounded_String (Text (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   function Has (Doc : Lines; Line : String) return Boolean is
   begin
      for L of Doc loop
         if To_String (L) = Line then
            return True;
         end if;
      end loop;
      return False;
   end Has;

   function Contains (Doc : Lines; Part : String) return Boolean is
   begin
      for L of Doc loop
         if Ada.Strings.Fixed.Index (To_String (L), Part) > 0 then
            return True;
         end if;
      end loop;
      return False;
   end Contains;

   procedure Check_Example (Doc : Lines) is
   begin
      Compare
        ("example code",
         Block_After (Doc, "<!-- code of ada/examples/hx_example.adb -->"),
         Read_Lines (Example_Path));
      Compare
        ("example output",
         Block_After (Doc, "<!-- output of ada/examples/hx_example.adb -->"),
         Split (Hx_Example.Run));
   end Check_Example;

   procedure Check_Function (Doc : Lines; Unit, Name : String) is
      Heading : constant String := "### " & Ada.Characters.Handling.To_Lower (Name);
      Spec    : constant Lines := Read_Lines ("src/" & Unit & ".ads");
   begin
      Assert (Contains (Spec, "function " & Name), Name & " is not in " & Unit & ".ads");
      Assert (Has (Doc, Heading), "docs/ada.md has no section " & Heading);
   end Check_Function;

   procedure Check_Functions (Doc : Lines) is
   begin
      Check_Function (Doc, "ricemath_flow", "Counterflow_Effectiveness");
      Check_Function (Doc, "ricemath_flow", "Parallel_Flow_Effectiveness");
      Check_Function (Doc, "ricemath_flow", "Phase_Change_Effectiveness");
      Check_Function (Doc, "ricemath_flow_inverse", "Counterflow_Ntu");
      Check_Function (Doc, "ricemath_flow_inverse", "Parallel_Flow_Ntu");
      Check_Function (Doc, "ricemath_flow_inverse", "Phase_Change_Ntu");
      Check_Function (Doc, "ricemath_shell_tube", "Shell_Tube_Effectiveness");
      Check_Function (Doc, "ricemath_shell_tube", "Shell_Tube_Ntu");
      Check_Function (Doc, "ricemath_shell_tube", "Series_Counterflow_Effectiveness");
      Check_Function (Doc, "ricemath_shell_tube", "Series_Counterflow_Unit_Effectiveness");
      Check_Function (Doc, "ricemath_shell_tube", "Series_Parallel_Effectiveness");
      Check_Function (Doc, "ricemath_shell_tube", "Series_Parallel_Unit_Effectiveness");
      Check_Function (Doc, "ricemath_crossflow_unmixed", "Crossflow_Unmixed_Effectiveness");
      Check_Function (Doc, "ricemath_crossflow_unmixed", "Crossflow_Unmixed_Effectiveness_Approx");
      Check_Function (Doc, "ricemath_crossflow_inverse", "Crossflow_Unmixed_Ntu");
      Check_Function (Doc, "ricemath_crossflow_mixed", "Crossflow_Cmax_Mixed_Effectiveness");
      Check_Function (Doc, "ricemath_crossflow_mixed", "Crossflow_Cmin_Mixed_Effectiveness");
      Check_Function (Doc, "ricemath_crossflow_mixed", "Crossflow_Both_Mixed_Effectiveness");
      Check_Function (Doc, "ricemath_crossflow_mixed", "Crossflow_Cmax_Mixed_Ntu");
      Check_Function (Doc, "ricemath_crossflow_mixed", "Crossflow_Cmin_Mixed_Ntu");
      Check_Function (Doc, "ricemath_crossflow_mixed", "Crossflow_Both_Mixed_Peak");
      Check_Function (Doc, "ricemath_crossflow_mixed", "Crossflow_Both_Mixed_Ntu");
      Check_Function (Doc, "ricemath_lmtd", "Log_Mean_Temperature_Difference");
      Check_Function (Doc, "ricemath_lmtd", "Counterflow_Lmtd");
      Check_Function (Doc, "ricemath_lmtd", "Parallel_Flow_Lmtd");
      Check_Function (Doc, "ricemath_lmtd", "P_And_R");
      Check_Function (Doc, "ricemath_lmtd", "Mean_Temperature_Difference");
      Check_Function (Doc, "ricemath_lmtd", "Ua_From_Temperatures");
      Check_Function (Doc, "ricemath_correction", "Shell_Tube_Correction_Factor");
      Check_Function (Doc, "ricemath_correction", "Shell_Tube_Max_P");
      Check_Function (Doc, "ricemath_correction", "Correction_Factor");
      Check_Function (Doc, "ricemath_rating", "Effectiveness");
      Check_Function (Doc, "ricemath_rating", "Rate");
   end Check_Functions;

   procedure Check_Alire is
      Alire : constant Lines := Read_Lines ("alire.toml");
      Prefix : constant String := "description = """;
   begin
      for L of Alire loop
         declare
            S : constant String := To_String (L);
         begin
            if S'Length >= Prefix'Length and then S (S'First .. S'First + Prefix'Length - 1) = Prefix
            then
               Assert (S'Length - Prefix'Length - 1 <= 72, "description is longer than 72");
            end if;
         end;
      end loop;
      for Field of
        [To_Unbounded_String ("long-description = "), To_Unbounded_String ("website = "),
         To_Unbounded_String ("authors = [""Kevin J. Rice""]"),
         To_Unbounded_String ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         To_Unbounded_String ("maintainers-logins = [""justanyone""]"),
         To_Unbounded_String ("licenses = "), To_Unbounded_String ("tags = ")]
      loop
         Assert (Contains (Alire, To_String (Field)), "alire.toml has no " & To_String (Field));
      end loop;
      Assert (Contains (Alire, "https://ricemath.com/hx"), "alire.toml has no link");
   end Check_Alire;

   procedure Run is
      Doc : constant Lines := Read_Lines (Doc_Path);
   begin
      Check_Example (Doc);
      Check_Functions (Doc);
      Check_Alire;
   end Run;

end Docs_Tests;
