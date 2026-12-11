import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0342 SongArranger: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0342" } });
  await measure(app, "0342 SongArranger mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0342 SONGARRANGER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
