import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2498 CheckpointList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2498" } });
  await measure(app, "2498 CheckpointList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
