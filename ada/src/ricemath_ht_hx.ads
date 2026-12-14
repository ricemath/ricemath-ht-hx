--  Heat exchanger relations: the version, the error value and the flow arrangement.
--  An error is a value, not an exception. The texts equal the Display texts of src/error.rs.

package Ricemath_Ht_Hx
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   Max_Text : constant := 96;

   subtype Text_Length is Natural range 0 .. Max_Text;

   --  A bounded text: the first Length characters of Data.
   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   is (T.Data (1 .. T.Length));

   type Error_Kind is (Invalid_Input, No_Value, No_Convergence);

   --  Why a function gave no value. Name is used by Invalid_Input only.
   type Error (Kind : Error_Kind := No_Value) is record
      Reason : Text;
      case Kind is
         when Invalid_Input =>
            Name : Text;

         when others =>
            null;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   function No_Convergence_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The Rust Display text: "invalid input NAME: REASON", "no value: REASON"
   --  or "no convergence: REASON".
   function Message (E : Error) return String;

   --  The flow arrangement of a two-stream heat exchanger.
   type Arrangement_Kind is
     (Counterflow,
      Parallel_Flow,
      Shell_Tube,
      Crossflow_Unmixed,
      Crossflow_Cmax_Mixed,
      Crossflow_Cmin_Mixed,
      Crossflow_Both_Mixed);

   --  Shell_Passes is used by Shell_Tube only (at least 1).
   type Arrangement (Kind : Arrangement_Kind := Counterflow) is record
      case Kind is
         when Shell_Tube =>
            Shell_Passes : Natural := 1;

         when others =>
            null;
      end case;
   end record;

   --  The result types over a float type. SPARK_Mode is Off: the unit holds float values that
   --  the later parts compute with, and the prover has no model of the checks these parts need.
   generic
      type Real is digits <>;
   package Real_Types
     with SPARK_Mode => Off
   is

      --  The result of a rating: the heat duty and the two outlet temperatures.
      type Rating is record
         Duty       : Real := 0.0;
         T_Hot_Out  : Real := 0.0;
         T_Cold_Out : Real := 0.0;
      end record;

      --  A value or an error.
      type Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Real := 0.0;

            when False =>
               Failure : Error;
         end case;
      end record;

      function Success (V : Real) return Result
      is (Ok => True, Value => V);

      function Failure (E : Error) return Result
      is (Ok => False, Failure => E);

   end Real_Types;

end Ricemath_Ht_Hx;
