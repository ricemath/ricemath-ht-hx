with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ada.Text_IO;
with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Fixture_Support with SPARK_Mode => Off is
   --  Test arithmetic compares binary64 oracle values with each row's bound.
   package Strings is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Row is record
      Fields : Strings.Vector;
      Line   : Positive;
   end record;
   package Rows is new Ada.Containers.Vectors (Positive, Row);
   type Table is record
      Columns : Strings.Vector;
      Rows    : Fixture_Support.Rows.Vector;
   end record;
   Fixture_Error : exception;
   function Read (File : Ada.Text_IO.File_Type) return Table;
   function Read (Path : String) return Table;
   function Column (T : Table; Name : String) return Positive;
   function Get (T : Table; R : Row; Name : String) return String;
   function Number (Text : String) return Real;
   function Oracle (Text : String) return Long_Float;
   type Real_Array is array (Positive range <>) of Real;
   function Arguments (T : Table; R : Row) return Real_Array;
   type Report is record
      Rows, Error_Rows, X_Rows, Mono_Steps : Natural := 0;
      Worst                                : Long_Float := 0.0;
   end record;
   generic
      with
        function Evaluate
          (Variant : String; Args : Real_Array) return Types.Result;
   procedure Replay (T : Table; Name : String; Summary : out Report);
end Fixture_Support;
