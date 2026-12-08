// Large Modelica source file for benchmarking end-to-end parsing
// This file represents a realistic complex system model

package ComplexSystemModel
  "A complex system model for benchmarking parsing performance"

  package Common
    "Common types and utilities"
    
    type Angle = Real(unit="rad");
    type AngularVelocity = Real(unit="rad/s");
    type Temperature = Real(unit="K", min=0);
    type Voltage = Real(unit="V");
    type Current = Real(unit="A");
    type Resistance = Real(unit="Ohm", min=0);
    type Capacitance = Real(unit="F", min=0);
    type Time = Real(unit="s", min=0);
    
    constant Real PI = 3.14159265358979;
    constant Real EPSILON = 1e-10;
    
  end Common;

  package Electrical
    "Electrical components and systems"
    
    model Resistor
      "A linear resistor"
      parameter Common.Resistance R = 1 "Resistance";
      Common.Voltage v "Voltage drop";
      Common.Current i "Current";
    equation
      v = R * i;
    end Resistor;
    
    model Capacitor
      "A linear capacitor"
      parameter Common.Capacitance C = 1 "Capacitance";
      Common.Voltage v "Voltage";
      Common.Current i "Current";
    equation
      i = C * der(v);
    end Capacitor;
    
    model Inductor
      "A linear inductor"
      parameter Real L = 1 "Inductance";
      Common.Voltage v "Voltage";
      Common.Current i "Current";
    equation
      v = L * der(i);
    end Inductor;
    
    model RCCircuit
      "A series RC circuit"
      parameter Common.Resistance R = 1 "Resistance";
      parameter Common.Capacitance C = 1 "Capacitance";
      Common.Voltage v_in "Input voltage";
      Common.Voltage v_out "Output voltage";
      Common.Current i "Current";
      
      Resistor r(R=R);
      Capacitor c(C=C);
    equation
      r.v = v_in - v_out;
      c.v = v_out;
      r.i = i;
      c.i = i;
    end RCCircuit;
    
    model PowerSupply
      "An idealized power supply"
      parameter Common.Voltage V_set = 5 "Set voltage";
      parameter Real tau = 0.1 "Time constant";
      Common.Voltage V_out "Output voltage";
      Common.Current I_out "Output current";
    equation
      tau * der(V_out) + V_out = V_set;
      I_out = 0;
    end PowerSupply;
    
  end Electrical;

  package Mechanical
    "Mechanical components and systems"
    
    model Mass
      "A point mass"
      parameter Real m = 1 "Mass";
      Real x "Position";
      Real v "Velocity";
      Real a "Acceleration";
      Real f "Applied force";
    equation
      v = der(x);
      a = der(v);
      f = m * a;
    end Mass;
    
    model Spring
      "A linear spring"
      parameter Real k = 1 "Spring constant";
      parameter Real x0 = 0 "Rest length";
      Real f "Force";
      Real x1 "Position 1";
      Real x2 "Position 2";
    equation
      f = k * ((x2 - x1) - x0);
    end Spring;
    
    model Damper
      "A linear damper"
      parameter Real c = 1 "Damping coefficient";
      Real f "Force";
      Real v1 "Velocity 1";
      Real v2 "Velocity 2";
    equation
      f = c * (v2 - v1);
    end Damper;
    
    model MassSpringDamper
      "A mass-spring-damper system"
      parameter Real m = 1 "Mass";
      parameter Real k = 1 "Spring constant";
      parameter Real c = 0.1 "Damping coefficient";
      
      Real x "Position";
      Real v "Velocity";
      Real f "Applied force";
      
      Mass mass(m=m);
      Spring spring(k=k);
      Damper damper(c=c);
    equation
      mass.x = x;
      mass.v = v;
      mass.f = f + spring.f + damper.f;
      
      spring.x1 = x;
      spring.x2 = 0;
      
      damper.v1 = v;
      damper.v2 = 0;
    end MassSpringDamper;
    
  end Mechanical;

  package Control
    "Control systems"
    
    model PIDController
      "A PID controller"
      parameter Real Kp = 1 "Proportional gain";
      parameter Real Ki = 0.1 "Integral gain";
      parameter Real Kd = 0.01 "Derivative gain";
      
      Real r "Reference signal";
      Real y "Measured signal";
      Real u "Control signal";
      Real e "Error";
      Real integral_e "Integral of error";
      Real derivative_e "Derivative of error";
    equation
      e = r - y;
      der(integral_e) = e;
      derivative_e = der(e);
      u = Kp * e + Ki * integral_e + Kd * derivative_e;
    end PIDController;
    
    model LowPassFilter
      "A first-order low-pass filter"
      parameter Real tau = 1 "Time constant";
      
      Real u_in "Input signal";
      Real u_out "Output signal";
    equation
      tau * der(u_out) + u_out = u_in;
    end LowPassFilter;
    
    model LinearSystem
      "A general linear system"
      parameter Real A[:, :] = [[1, 0]; [0, 1]] "State matrix";
      parameter Real B[:, :] = [[1]; [0]] "Input matrix";
      parameter Real C[:, :] = [[1, 0]] "Output matrix";
      parameter Real D[:, :] = [[0]] "Feedthrough matrix";
      
      input Real u "Input";
      output Real y "Output";
      Real x[size(A, 1)] "State";
    equation
      der(x) = A * x + B * {u};
      y = (C * x + D * {u})[1];
    end LinearSystem;
    
    model ControlledProcess
      "A process with feedback control"
      parameter Real Kp = 1 "Plant gain";
      parameter Real tau_p = 1 "Plant time constant";
      parameter Real tau_c = 0.1 "Controller time constant";
      
      Real r "Reference";
      Real y "Process output";
      Real u "Control signal";
      
      PIDController controller(Kp=1, Ki=0.1, Kd=0.01);
      LowPassFilter process_filter(tau=tau_p);
      LowPassFilter controller_filter(tau=tau_c);
    equation
      controller.r = r;
      controller.y = y;
      u = controller.u;
      
      process_filter.u_in = Kp * u;
      process_filter.u_out = y;
      
      controller_filter.u_in = u;
    end ControlledProcess;
    
  end Control;

  model SystemSimulation
    "Top-level system combining electrical and mechanical components"
    
    // Parameters
    parameter Common.Resistance R_load = 10 "Load resistance";
    parameter Common.Temperature T_ref = 300 "Reference temperature";
    parameter Real m_system = 5 "System mass";
    parameter Real k_spring = 100 "Spring constant";
    
    // Variables
    Real time_start = 0;
    Real time_current;
    Common.Voltage supply_voltage;
    Common.Current supply_current;
    Real displacement;
    Real velocity;
    Real acceleration;
    
    // Components
    Electrical.PowerSupply power_supply;
    Electrical.RCCircuit filter_circuit(R=100, C=1e-6);
    Mechanical.MassSpringDamper mechanical_system(m=m_system, k=k_spring, c=1);
    Control.PIDController position_controller(Kp=10, Ki=1, Kd=0.5);
    Control.LowPassFilter sensor_filter(tau=0.05);
    
  equation
    // Time tracking
    time_current = time;
    
    // Power supply subsystem
    power_supply.V_set = 5.0;
    supply_voltage = power_supply.V_out;
    supply_current = power_supply.I_out;
    
    // Filter circuit
    filter_circuit.v_in = supply_voltage;
    
    // Mechanical subsystem
    mechanical_system.f = 1.0;
    displacement = mechanical_system.x;
    velocity = mechanical_system.v;
    acceleration = mechanical_system.a;
    
    // Control subsystem
    position_controller.r = 0.0;
    sensor_filter.u_in = displacement;
    position_controller.y = sensor_filter.u_out;
    
    // Simulation logic
    if time_current < 1.0 then
      power_supply.V_set = 5.0;
    elseif time_current < 2.0 then
      power_supply.V_set = 10.0;
    else
      power_supply.V_set = 5.0;
    end if;
    
  end SystemSimulation;

  model TestBench
    "A comprehensive test bench for the system"
    
    SystemSimulation system;
    
  equation
    // Initialize and run simulation
  
  end TestBench;

  // Additional test models for benchmarking
  
  model TestModel1
    "First test model with multiple equations"
    Real x, y, z;
    parameter Real a = 1, b = 2, c = 3;
  equation
    der(x) = a * x + b * y;
    der(y) = b * y + c * z;
    der(z) = c * z + x;
    0 = x + y + z;
  end TestModel1;

  model TestModel2
    "Second test model with complex structure"
    Real u[10];
    Real v[10];
    parameter Real M[10, 10] = identity(10);
  equation
    for i in 1:10 loop
      der(u[i]) = sum(M[i, :] .* v);
    end for;
  end TestModel2;

  model TestModel3
    "Third test model with function calls"
    Real x, y;
  equation
    der(x) = sin(y);
    der(y) = cos(x) * exp(-0.1 * time);
  end TestModel3;

  model TestModel4
    "Fourth test model with conditionals"
    Real x;
  equation
    when x > 0 then
      reinit(x, 0);
    end when;
    der(x) = 1 - x * x;
  end TestModel4;

  model TestModel5
    "Fifth test model with complex declarations"
    type MyReal = Real(min=0, max=100, unit="m");
    type MyAngle = Real(unit="rad", min=-Common.PI, max=Common.PI);
    
    MyReal position;
    MyAngle angle;
    Real[3] vector_state;
    Real[3, 3] matrix_state;
  equation
    der(position) = 1;
    der(angle) = 0.1;
    for i in 1:3 loop
      der(vector_state[i]) = i;
    end for;
  end TestModel5;

end ComplexSystemModel;
