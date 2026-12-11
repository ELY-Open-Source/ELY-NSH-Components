import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1220 OpenApiDocs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1220" } });
  await measure(app, "1220 OpenApiDocs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1220 OPENAPIDOCS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
