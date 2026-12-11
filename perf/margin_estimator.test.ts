import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0393 MarginEstimator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0393" } });
  await measure(app, "0393 MarginEstimator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0393 MARGINESTIMATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
