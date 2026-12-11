import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2281 CompressedAir: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2281" } });
  await measure(app, "2281 CompressedAir mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2281 COMPRESSEDAIR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
