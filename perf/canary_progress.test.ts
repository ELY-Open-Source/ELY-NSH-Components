import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1191 CanaryProgress: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1191" } });
  await measure(app, "1191 CanaryProgress mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1191 CANARYPROGRESS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
