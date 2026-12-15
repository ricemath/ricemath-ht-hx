with Ada.Characters.Handling;
with Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ricemath_Floats;

package body Fixture_Support with SPARK_Mode => Off is
   --  Oracle comparisons use floating arithmetic.
   package Math is new Ricemath_Floats (Real);
   use Ada.Strings.Unbounded;
   use type Ada.Containers.Count_Type;
   function Split (Line : String) return Strings.Vector is
      Result : Strings.Vector;
      First : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;
   function Read (File : Ada.Text_IO.File_Type) return Table is
      Result : Table;
      Line_No : Natural := 0;
   begin
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw : constant String := Ada.Text_IO.Get_Line (File);
            Last : constant Natural := Raw'Last -
              Boolean'Pos (Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR);
            Line : constant String := Raw (Raw'First .. Last);
            Fields : constant Strings.Vector := Split (Line);
         begin
            Line_No := Line_No + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif Result.Columns.Is_Empty and then Line'Length > 0 then
               Result.Columns := Fields;
            elsif Result.Columns.Is_Empty or else Fields.Length /= Result.Columns.Length then
               raise Fixture_Error with "fixture line" & Line_No'Image & ": field count";
            else
               Result.Rows.Append (Row'(Fields, Line_No));
            end if;
         end;
      end loop;
      if Result.Columns.Is_Empty then
         raise Fixture_Error with "fixture has no header";
      end if;
      return Result;
   end Read;
   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      return Result : constant Table := Read (File) do
         Ada.Text_IO.Close (File);
      end return;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;
   function Column (T : Table; Name : String) return Positive is
   begin
      for I in T.Columns.First_Index .. T.Columns.Last_Index loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      raise Fixture_Error with "missing column " & Name;
   end Column;
   function Get (T : Table; R : Row; Name : String) return String
   is (R.Fields (Column (T, Name)));
   function Oracle (Text : String) return Long_Float is
      function Decode is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Lower = "nan" then
         return Decode (16#7FF8_0000_0000_0000#);
      elsif Lower = "inf" or Lower = "+inf" then
         return Decode (16#7FF0_0000_0000_0000#);
      elsif Lower = "-inf" then
         return Decode (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number: " & Text;
   end Oracle;
   function Number (Text : String) return Real is (Real (Oracle (Text)));
   function Arguments (T : Table; R : Row) return Real_Array is
      Result : Real_Array (1 .. 5);
      Count : Natural := 0;
   begin
      for Key of Strings.Vector'(Split ("a1" & ASCII.HT & "a2" & ASCII.HT &
                                        "a3" & ASCII.HT & "a4" & ASCII.HT & "a5")) loop
         if Get (T, R, Key) /= "-" then
            Count := Count + 1;
            Result (Count) := Number (Get (T, R, Key));
         end if;
      end loop;
      return Result (1 .. Count);
   exception
      when Fixture_Error =>
         raise Fixture_Error with "fixture line" & R.Line'Image & ": bad argument";
   end Arguments;
   function Error_Key (Got : Types.Result) return String is
     (if Got.Ok then "-" else
        (case Got.Failure.Kind is
           when Ricemath_Ht_Hx.Invalid_Input =>
             "InvalidInput:" & Ricemath_Ht_Hx.Image (Got.Failure.Name),
           when Ricemath_Ht_Hx.No_Value => "NoValue",
           when Ricemath_Ht_Hx.No_Convergence => "NoConvergence"));
   procedure Replay (T : Table; Name : String; Summary : out Report) is
      type Previous is record
         Key : Unbounded_String;
         Value, Bound : Long_Float;
      end record;
      package History is new Ada.Containers.Vectors (Positive, Previous);
      Last : History.Vector;
      Failures : Unbounded_String;
      procedure Check (Ok : Boolean; R : Row; Detail : String) is
      begin
         if not Ok then
            Append (Failures, " line" & R.Line'Image & ": " & Detail);
         end if;
      end Check;
      procedure Check_Row (R : Row) is
         function Cell (Key : String) return String is (Get (T, R, Key));
         function Num (Key : String) return Long_Float is (Oracle (Cell (Key)));
         Got : constant Types.Result := Evaluate (Cell ("variant"), Arguments (T, R));
         Key : constant Unbounded_String :=
           To_Unbounded_String (Cell ("variant") & ASCII.HT & Cell ("a2"));
      begin
         Summary.Rows := Summary.Rows + 1;
         Check (Error_Key (Got) = Cell ("error"), R, "error kind or field");
         if Cell ("error") /= "-" then
            Summary.Error_Rows := Summary.Error_Rows + 1;
         elsif Got.Ok then
            declare
               Y : constant Long_Float := Long_Float (Got.Value);
               O : constant Long_Float := Num ("o");
               Unit : constant Long_Float := Long_Float (Math.Epsilon) * Num ("scale");
               Bound : constant Long_Float := Num ("k") * Unit;
            begin
               Check (abs (Y - O) <= Bound, R, "O: outside bound");
               if Unit > 0.0 then
                  Summary.Worst := Long_Float'Max (Summary.Worst, abs (Y - O) / Unit);
               end if;
               if Cell ("x") /= "-" then
                  Summary.X_Rows := Summary.X_Rows + 1;
                  Check (abs (Y - Num ("x")) <= Bound + abs (Num ("x") - O), R, "X");
               end if;
               if Cell ("mono") = "up" then
                  for P of Last loop
                     if P.Key = Key then
                        Summary.Mono_Steps := Summary.Mono_Steps + 1;
                        Check (P.Value - Y <= 2.0 * Long_Float'Max (Bound, P.Bound),
                               R, "P: not rising");
                        P := (Key, Y, Bound);
                        return;
                     end if;
                  end loop;
                  Last.Append (Previous'(Key, Y, Bound));
               end if;
            end;
         end if;
      end Check_Row;
   begin
      Summary := (others => <>);
      for R of T.Rows loop
         if Get (T, R, "function") = Name then
            Check_Row (R);
         end if;
      end loop;
      if Summary.Rows = 0 then
         raise Fixture_Error with "no rows of " & Name;
      elsif Length (Failures) > 0 then
         raise Fixture_Error with "failed rows:" & To_String (Failures);
      end if;
   end Replay;
end Fixture_Support;
