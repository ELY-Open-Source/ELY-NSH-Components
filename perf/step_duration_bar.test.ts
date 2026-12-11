import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1181 StepDurationBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1181" } });
  await measure(app, "1181 StepDurationBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1181 STEPDURATIONBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
