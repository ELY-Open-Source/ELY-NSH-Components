import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0390 AlgoOrderPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0390" } });
  await measure(app, "0390 AlgoOrderPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0390 ALGOORDERPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
