import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1274 TrackHeader: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1274" } });
  await measure(app, "1274 TrackHeader theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
