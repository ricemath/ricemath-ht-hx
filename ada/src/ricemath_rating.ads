with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Rating with SPARK_Mode => Off, Pure is
   --  Float arithmetic preserves the Rust operation order.
   type Rating_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Types.Rating;

         when False =>
            Failure : Ricemath_Ht_Hx.Error;
      end case;
   end record;
   --  Dimensionless Q/(Cmin*deltaT) from ntu=UA/Cmin and cr=Cmin/Cmax.
   --  Dispatch to the arrangement relation; its input and result errors propagate.
   function Effectiveness
     (Layout : Ricemath_Ht_Hx.Arrangement; Ntu, Cr : Real) return Types.Result;
   --  Q=(eps*Cmin)*deltaT; outlets=Tin +/- (eps*(Cmin/C))*deltaT.
   --  Temperatures share one unit. Capacities and UA in W/K give duty in W.
   --  Invalid_Input checks: finite inlets, cold<=hot, positive capacities, UA>=0,
   --  then arrangement errors (including derived NTU). No_Value: nonfinite results.
   function Rate
     (Layout                                 : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua : Real) return Rating_Result;
   --  Dimensionless NTU from effectiveness and cr: the inverse of Effectiveness.
   --  Dispatch to the inverse of the arrangement; its errors propagate. Crossflow with both
   --  fluids mixed has no inverse: Invalid_Input, name arrangement.
   function Ntu
     (Layout : Ricemath_Ht_Hx.Arrangement; Effectiveness, Cr : Real)
      return Types.Result;
   --  UA=NTU*Cmin for the duty. Invalid_Input checks: finite inlets, cold<=hot, positive
   --  capacities, duty>=0, then arrangement errors. No_Value: nonfinite results, or equal
   --  inlets with a nonzero duty.
   function Size_Ua
     (Layout                                   : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In, T_Cold_In, C_Hot, C_Cold, Duty : Real) return Types.Result;
   type Pair_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            T_Hot, T_Cold : Real := 0.0;

         when False =>
            Failure : Ricemath_Ht_Hx.Error;
      end case;
   end record;
   --  Hot and cold temperatures at the fraction Z of the area; Z=0 is the hot inlet.
   --  Checks as for Rate, then z finite in [0,1]. No_Value: nonfinite results.
   function Counterflow_Temperatures_At
     (T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua, Z : Real) return Pair_Result;
   function Parallel_Flow_Temperatures_At
     (T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua, Z : Real) return Pair_Result;
end Ricemath_Rating;
