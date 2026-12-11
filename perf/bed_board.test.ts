import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0863 BedBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0863" } });
  await measure(app, "0863 BedBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0863 BEDBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
