import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0760 DispatchBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0760" } });
  await measure(app, "0760 DispatchBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0760 DISPATCHBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
