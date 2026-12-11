import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2511 StreetlightStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2511" } });
  await measure(app, "2511 StreetlightStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2511 STREETLIGHTSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
