import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1942 SafetyNumber: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1942" } });
  await measure(app, "1942 SafetyNumber mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1942 SAFETYNUMBER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
