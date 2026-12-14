--  The result types over a float type. SPARK_Mode is Off: the unit holds float values that the
--  later parts compute with, and the prover has no model of the checks that these parts need.

generic
   type Real is digits <>;
package Ricemath_Ht_Hx.Real_Types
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

end Ricemath_Ht_Hx.Real_Types;
