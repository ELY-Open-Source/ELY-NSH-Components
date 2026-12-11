import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2268 SafetyPermit: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2268" } });
  await measure(app, "2268 SafetyPermit mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2268 SAFETYPERMIT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
