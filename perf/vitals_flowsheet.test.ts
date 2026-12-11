import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0858 VitalsFlowsheet: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0858" } });
  await measure(app, "0858 VitalsFlowsheet mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0858 VITALSFLOWSHEET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
