import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2354 IsolationStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2354" } });
  await measure(app, "2354 IsolationStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2354 ISOLATIONSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
