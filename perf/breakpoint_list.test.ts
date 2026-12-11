import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1263 BreakpointList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1263" } });
  await measure(app, "1263 BreakpointList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1263 BREAKPOINTLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
