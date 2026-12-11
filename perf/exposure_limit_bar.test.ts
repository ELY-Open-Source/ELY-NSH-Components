import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0439 ExposureLimitBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0439" } });
  await measure(app, "0439 ExposureLimitBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0439 EXPOSURELIMITBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
