import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1756 TransitPass: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1756" } });
  await measure(app, "1756 TransitPass mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1756 TRANSITPASS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
