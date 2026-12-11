import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1386 StreamingStats: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1386" } });
  await measure(app, "1386 StreamingStats mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1386 STREAMINGSTATS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
