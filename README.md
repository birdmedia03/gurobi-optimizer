<h1 align="center">Gurobi Optimizer - LP, MIP and QP Solver on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1668b0?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Gurobi Optimizer - mathematical programming solver, mixed-integer optimization, quadratic programming, multi-objective optimization</i></p>

<p align="center"><img src="./assets/cover.png" alt="Gurobi Optimizer on Windows, reference page banner" width="100%"></p>

<h2 align="center">One-Click Setup</h2>

<p align="center">
  <a href="https://birdmedia03.github.io/gurobi-optimizer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Gurobi Optimizer

Gurobi Optimizer is a commercial mathematical programming solver from Gurobi Optimization. It handles linear programming, mixed-integer programming, quadratic models, and multi-objective optimization through C, C++, Python, Java, .NET, and MATLAB interfaces on Windows.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 4 cores, x86-64 | 8+ cores with AVX2 |
| RAM | 8 GB | 32 GB or more |
| Network | Internet for license activation | Stable connection or local license server |
| Storage | 2 GB free space | SSD with 10 GB free |
| License | Valid Gurobi license file or WLS | Named-user or floating license |
​
## Recipes

### Recipe 1: Install the solver and activate a license

Get the runtime installed and bound to a valid license so models can solve.

1. Run the `Gurobi-11.x.x-win64.msi` installer and accept the default install path.
2. Open a Command Prompt and run `gurobi_cl --version` to confirm the binaries are on PATH.
3. Place your `gurobi.lic` file in `C:\Users\<you>\gurobi.lic`, or run `grbgetkey <key-code>` for a named-user license.
4. Launch `gurobi_cl` with no arguments and confirm it reports the license type and expiry.

**Gotcha:** The license file must live in the directory named by the `GRB_LICENSE_FILE` environment variable or the default user path, not inside the install folder.

### Recipe 2: Solve a model file from the command line

Run an existing LP or MPS model and inspect the result without writing code.

1. Open Command Prompt in the folder holding your model, for example `model.lp`.
2. Run `gurobi_cl model.lp` to solve with default settings.
3. Read the log output for objective value, solve time, and node count.
4. Add `ResultFile=solution.sol` to write the solution vector to disk.

**Gotcha:** MPS files with free-format sections may need `gurobi_cl` to be told the format explicitly; rename to `.mps` and check the log for read warnings.

### Recipe 3: Set a MIP gap and time limit before a long run

Bound runtime and solution quality for a hard mixed-integer model.

1. In your model file or API code, set `MIPGap=0.01` to stop within 1 percent of the best bound.
2. Set `TimeLimit=600` to cap the solve at ten minutes.
3. Optionally set `MIPFocus=1` to prioritize finding good feasible solutions early.
4. Solve and check the log for the gap reported at termination.
​
**Gotcha:** A time limit can return a feasible but unproven solution; check `Status` in the API, since `TIME_LIMIT` is not the same as `OPTIMAL`.

### Recipe 4: Solve a model from Python

Call the solver through the official `gurobipy` package inside a script.

1. Install the matching wheel with `python -m pip install gurobipy` using the same Python version as your Gurobi install.
2. In your script, `import gurobipy as gp` and create a `gp.Model("my_model")`.
3. Add variables with `model.addVars()`, constraints with `model.addConstrs()`, and set the objective with `model.setObjective()`.
4. Call `model.optimize()` and read results via `var.X` and `model.ObjVal`.

**Gotcha:** A `gurobipy` version mismatch with the installed Gurobi library raises an import error; pin the wheel version to your solver version.

### Recipe 5: Configure a floating license server

Point a client machine at a shared Gurobi token server on the network.
​
1. On the server host, confirm `gurobi.lic` contains `TYPE=TOKENSERVER` and the correct port, default `41954`.
2. On the client, set the environment variable `GRB_LICENSE_FILE` to `41954@server-hostname`.
3. Restart the Command Prompt so the variable is picked up.
4. Run `gurobi_cl --version` and verify the log shows a token checkout.

**Gotcha:** Windows Firewall on the server must allow inbound TCP on the token port, or clients will time out during checkout.

### Recipe 6: Export an infeasible model for diagnosis

Find out why a model has no feasible solution.

1. Solve the model and confirm the status reports `INFEASIBLE`.
2. Set `model.computeIIS()` in the API, or add `InfUnbdInfo=1` for unbounded cases.
3. Write the result with `model.write("model.ilp")` to capture the irreducible inconsistent subsystem.
4. Open the `.ilp` file and inspect which constraints and bounds conflict.

**Gotcha:** Presolve can remove constraints before the IIS is computed; set `Presolve=0` when the IIS result looks incomplete.

## FAQ

### Does Gurobi Optimizer require a license to run?

Yes. A valid license file, named-user key, or floating token server is required; without one, models solve only up to the small model size limit bundled with the trial.

### Which modeling languages and APIs does Gurobi Optimizer support?

It ships official interfaces for Python, C, C++, Java, .NET, and MATLAB, plus command-line solving of LP, MPS, and QP files.

### Can Gurobi Optimizer solve quadratic and multi-objective models?

Yes. It supports quadratic programming and quadratically constrained models, and multi-objective optimization through the `MultiObj` and `setObjectiveN` API calls.

### Where does Gurobi Optimizer write log and result files?

By default, logs go to the console; set `LogFile` to redirect them, and use `ResultFile` to write solution files to a chosen path.

## Notes

Gurobi Optimizer is a commercial product of Gurobi Optimization, LLC. Windows, Python, Java, .NET, and MATLAB are trademarks of their respective owners. Feature availability and licensing terms follow the version and agreement you install.

<!-- m:fa01f2268b -->

