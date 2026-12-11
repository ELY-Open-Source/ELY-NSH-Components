import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0432 CorrelationMatrix: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0432" } });
  await measure(app, "0432 CorrelationMatrix mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0432 CORRELATIONMATRIX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
