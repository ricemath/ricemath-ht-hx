package body Ricemath_Ht_Hx
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      Result : Text;
   begin
      Result.Length := S'Length;
      Result.Data (1 .. S'Length) := S;
      return Result;
   end To_Text;

   function Invalid (Name, Reason : String) return Error
   is (Kind   => Invalid_Input,
       Reason => To_Text (Reason),
       Name   => To_Text (Name));

   function No_Value_Error (Reason : String) return Error
   is (Kind => No_Value, Reason => To_Text (Reason));

   function No_Convergence_Error (Reason : String) return Error
   is (Kind => No_Convergence, Reason => To_Text (Reason));

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input  =>
            return "invalid input " & Image (E.Name) & ": " & Image (E.Reason);

         when No_Value       =>
            return "no value: " & Image (E.Reason);

         when No_Convergence =>
            return "no convergence: " & Image (E.Reason);
      end case;
   end Message;

end Ricemath_Ht_Hx;
