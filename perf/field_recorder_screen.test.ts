import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1347 FieldRecorderScreen: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1347" } });
  await measure(app, "1347 FieldRecorderScreen mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1347 FIELDRECORDERSCREEN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
