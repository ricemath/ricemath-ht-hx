with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ricemath_Floats;

package body Fixture_Support
  with SPARK_Mode => Off
is
   package Math is new Ricemath_Floats (Real);
   use Ada.Strings.Unbounded;
   use type Ada.Containers.Count_Type;

   function Split (Line : String) return Strings.Vector is
      Result : Strings.Vector;
      First  : Positive := Line'First;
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
      Result  : Table;
      Line_No : Natural := 0;
   begin
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Line : constant String :=
              (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
               then Raw (Raw'First .. Raw'Last - 1)
               else Raw);
         begin
            Line_No := Line_No + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif Result.Columns.Is_Empty and then Line'Length > 0 then
               Result.Columns := Split (Line);
            else
               declare
                  Fields : constant Strings.Vector := Split (Line);
               begin
                  if Result.Columns.Is_Empty
                    or else Fields.Length /= Result.Columns.Length
                  then
                     raise Fixture_Error
                       with "fixture line" & Line_No'Image & ": field count";
                  end if;
                  Result.Rows.Append (Row'(Fields, Line_No));
               end;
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
      declare
         Result : constant Table := Read (File);
      begin
         Ada.Text_IO.Close (File);
         return Result;
      end;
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

   function Get (T : Table; R : Row; Name : String) return String is
   begin
      return R.Fields (Column (T, Name));
   end Get;

   function Oracle (Text : String) return Long_Float is
      function Decode is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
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

   function Number (Text : String) return Real
   is (Real (Oracle (Text)));

   function Arguments (T : Table; R : Row) return Real_Array is
      Result : Real_Array (1 .. 5);
      Count  : Natural := 0;
   begin
      for I in 1 .. 5 loop
         declare
            Key  : constant String :=
              "a" & Ada.Strings.Fixed.Trim (I'Image, Ada.Strings.Both);
            Text : constant String := Get (T, R, Key);
         begin
            if Text /= "-" then
               Count := Count + 1;
               Result (Count) := Number (Text);
            end if;
         end;
      end loop;
      return Result (1 .. Count);
   exception
      when Fixture_Error =>
         raise Fixture_Error
           with "fixture line" & R.Line'Image & ": bad argument";
   end Arguments;

   function Error_Key (Got : Types.Result) return String is
      use Ricemath_Ht_Hx;
   begin
      if Got.Ok then
         return "-";
      end if;
      case Got.Failure.Kind is
         when Invalid_Input  =>
            return "InvalidInput:" & Image (Got.Failure.Name);

         when No_Value       =>
            return "NoValue";

         when No_Convergence =>
            return "NoConvergence";
      end case;
   end Error_Key;

   type Previous is record
      Variant, A2  : Unbounded_String;
      Value, Bound : Long_Float;
   end record;
   package History is new Ada.Containers.Vectors (Positive, Previous);

   procedure Monotonic
     (T        : Table;
      R        : Row;
      Y, Bound : Long_Float;
      Last     : in out History.Vector;
      Summary  : in out Report;
      Failures : in out Unbounded_String)
   is
      V : constant Unbounded_String :=
        To_Unbounded_String (Get (T, R, "variant"));
      A : constant Unbounded_String := To_Unbounded_String (Get (T, R, "a2"));
   begin
      for I in Last.First_Index .. Last.Last_Index loop
         if Last (I).Variant = V and Last (I).A2 = A then
            Summary.Mono_Steps := Summary.Mono_Steps + 1;
            if not (Last (I).Value - Y
                    <= 2.0 * Long_Float'Max (Bound, Last (I).Bound))
            then
               Append (Failures, " line" & R.Line'Image & ": P: not rising");
            end if;
            Last.Replace_Element (I, (V, A, Y, Bound));
            return;
         end if;
      end loop;
      Last.Append (Previous'(V, A, Y, Bound));
   end Monotonic;

   procedure Replay (T : Table; Name : String; Summary : out Report) is
      Last     : History.Vector;
      Failures : Unbounded_String;
      procedure Check (Ok : Boolean; R : Row; Detail : String) is
      begin
         if not Ok then
            Append (Failures, " line" & R.Line'Image & ": " & Detail);
         end if;
      end Check;
      procedure Check_Row (R : Row) is
         Got  : constant Types.Result :=
           Evaluate (Get (T, R, "variant"), Arguments (T, R));
         Want : constant String := Get (T, R, "error");
      begin
         Summary.Rows := Summary.Rows + 1;
         Check (Error_Key (Got) = Want, R, "error kind or field");
         if Want /= "-" then
            Summary.Error_Rows := Summary.Error_Rows + 1;
         elsif Got.Ok then
            declare
               Y     : constant Long_Float := Long_Float (Got.Value);
               O     : constant Long_Float := Oracle (Get (T, R, "o"));
               Unit  : constant Long_Float :=
                 Long_Float (Math.Epsilon) * Oracle (Get (T, R, "scale"));
               Bound : constant Long_Float := Oracle (Get (T, R, "k")) * Unit;
            begin
               Check (abs (Y - O) <= Bound, R, "O: outside bound");
               if Unit > 0.0 then
                  Summary.Worst :=
                    Long_Float'Max (Summary.Worst, abs (Y - O) / Unit);
               end if;
               if Get (T, R, "x") /= "-" then
                  declare
                     X : constant Long_Float := Oracle (Get (T, R, "x"));
                  begin
                     Summary.X_Rows := Summary.X_Rows + 1;
                     Check
                       (abs (Y - X) <= Bound + abs (X - O),
                        R,
                        "X: outside bound");
                  end;
               end if;
               if Get (T, R, "mono") = "up" then
                  Monotonic (T, R, Y, Bound, Last, Summary, Failures);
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
      end if;
      if Length (Failures) > 0 then
         raise Fixture_Error with "failed rows:" & To_String (Failures);
      end if;
   end Replay;
end Fixture_Support;
