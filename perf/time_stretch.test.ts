import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1340 TimeStretch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1340" } });
  await measure(app, "1340 TimeStretch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1340 TIMESTRETCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
