import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1137 DataRetention: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1137" } });
  await measure(app, "1137 DataRetention mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1137 DATARETENTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
