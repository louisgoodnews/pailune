//! Fixture XML documents for the XML patch tests.

use super::super::*;

/// Shaped like the game's files: BOM, several roots, comments, `</>`.
pub(super) const TEXTURES: &str = "\u{feff}<Texture Name=\"a\" Filename=\"UI/a.dds\" GetRect=\"1,1,70,70\"/>\n<Texture Name=\"b\" Filename=\"UI/b.dds\" GetRect=\"1,73,70,70\"/>\n";

/// A nested fixture document with repeated element names.
pub(super) const NESTED: &str = "\u{feff}<!-- do not edit <Prefab> by hand -->\n<PrefabObstacleData>\n\t<Prefab Name=\"/obj/bomb.prefab\">\n\t\t<Obstacle ShapeType=\"Box\" Scale=\"1.f\"/>\n\t</>\n\t<Prefab Name=\"/obj/rock.prefab\">\n\t\t<Obstacle ShapeType=\"Sphere\"/>\n\t</Prefab>\n</PrefabObstacleData>\n";
