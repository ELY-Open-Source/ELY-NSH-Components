import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0780 StopSequenceList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0780" } });
  await measure(app, "0780 StopSequenceList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0780 STOPSEQUENCELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
