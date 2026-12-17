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
end Ricemath_Rating;
