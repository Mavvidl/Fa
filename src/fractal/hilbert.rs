//! Courbe de Hilbert : conversion entre un point 2D et sa position le long
//! d'une courbe qui visite chaque case d'une grille 2^order × 2^order une fois.

use super::Point2D;
use crate::error::{FaFsError, FaFsResult};

/// Courbe d'ordre `order`, sur une grille de côté `2^order`.
#[derive(Debug, Clone, Copy)]
pub struct HilbertCurve {
    pub order: u32,
}

impl HilbertCurve {
    /// Crée une courbe. L'ordre doit être entre 1 et 16 :
    /// à 16, les distances vont jusqu'à 2^32 - 1.
    pub fn new(order: u32) -> FaFsResult<Self> {
        if order == 0 || order > 16 {
            return Err(FaFsError::FractalError(
                "Hilbert order must be between 1 and 16".into(),
            ));
        }

        Ok(Self { order })
    }

    /// Point (x, y) -> distance sur la courbe.
    /// Retourne une erreur si le point est hors de la grille.
    pub fn encode(&self, point: Point2D) -> FaFsResult<u64> {
        let size = 1u32 << self.order;

        if point.x >= size || point.y >= size {
            return Err(FaFsError::FractalError(
                "Point outside Hilbert grid".into(),
            ));
        }

        // Copies de travail, réorientées à chaque niveau.
        let mut x = point.x;
        let mut y = point.y;
        let mut distance = 0u64;
        // Côté d'un quadrant : on part des 4 grands, puis on affine.
        let mut scale = size / 2;

        while scale > 0 {
            // (rx, ry) : dans quel quadrant se trouve le point à ce niveau.
            let rx = u32::from((x & scale) != 0);
            let ry = u32::from((y & scale) != 0);

            // Ordre de visite (rx, ry) : (0,0)=0, (0,1)=1, (1,1)=2, (1,0)=3.
            // `(3 * rx) ^ ry` donne ce rang ; chaque quadrant avant le nôtre
            // contient scale² cases.
            distance +=
                u64::from(scale) * u64::from(scale)
                * u64::from((3 * rx) ^ ry);

            // Les quadrants du bas sont pivotés : on revient à l'orientation
            // de base. rx == 1 : symétrie centrale ; puis échange des axes.
            if ry == 0 {
                if rx == 1 {
                    // Correction : `scale - 1 - x` débordait, car x >= scale ici.
                    x = size - 1 - x;
                    y = size - 1 - y;
                }

                std::mem::swap(&mut x, &mut y);
            }

            // Invariant : les transformations restent dans la grille.
            debug_assert!(x < size && y < size);
            scale /= 2;
        }

        debug_assert!(distance < u64::from(size) * u64::from(size));
        Ok(distance)
    }

    /// Distance -> point (x, y). Opération inverse de `encode`.
    /// Retourne une erreur si `distance >= size²`.
    pub fn decode(&self, distance: u64) -> FaFsResult<Point2D> {
        let size = 1u32 << self.order;
        let total = u64::from(size) * u64::from(size);

        if distance >= total {
            return Err(FaFsError::FractalError(
                "Hilbert distance outside valid range".into(),
            ));
        }

        let mut x = 0u32;
        let mut y = 0u32;
        // `t` : chiffres en base 4 restant à lire, du plus faible au plus fort.
        let mut t = distance;
        // On construit le point du plus petit carré vers le plus grand.
        let mut scale = 1u32;

        while scale < size {
            // Retrouve le quadrant à partir des 2 bits de poids faible de `t`.
            let rx = 1 & (t / 2) as u32;
            let ry = 1 & ((t ^ u64::from(rx)) as u32);

            // Invariant : (x, y) est dans le sous-carré de côté `scale`.
            debug_assert!(x < scale && y < scale);

            // Réoriente le sous-carré déjà construit avant de le placer.
            if ry == 0 {
                if rx == 1 {
                    x = scale - 1 - x;
                    y = scale - 1 - y;
                }

                std::mem::swap(&mut x, &mut y);
            }

            // Déplace le sous-carré dans son quadrant.
            x += scale * rx;
            y += scale * ry;

            // Passe au chiffre suivant et au niveau supérieur.
            t /= 4;
            scale *= 2;
        }

        debug_assert!(x < size && y < size);
        Ok(Point2D { x, y })
    }
}

// Tests compilés uniquement avec `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Raccourci : `decode` renvoyant un tuple.
    fn xy(curve: &HilbertCurve, d: u64) -> (u32, u32) {
        let p = curve.decode(d).expect("distance valide");
        (p.x, p.y)
    }

    /// Raccourci : `encode` à partir de deux coordonnées.
    fn dist(curve: &HilbertCurve, x: u32, y: u32) -> u64 {
        curve.encode(Point2D { x, y }).expect("point valide")
    }

    /// Valeurs de référence à l'ordre 1.
    #[test]
    fn ordre_1() {
        let c = HilbertCurve::new(1).unwrap();
        for (d, (x, y)) in [(0, 0), (0, 1), (1, 1), (1, 0)].into_iter().enumerate() {
            assert_eq!(xy(&c, d as u64), (x, y));
            assert_eq!(dist(&c, x, y), d as u64);
        }
    }

    /// Exhaustif : bijection, continuité et extrémités.
    #[test]
    fn proprietes_exhaustives_ordres_1_a_8() {
        for order in 1..=8 {
            let c = HilbertCurve::new(order).unwrap();
            let size = 1u32 << order;
            let total = u64::from(size) * u64::from(size);

            assert_eq!(xy(&c, 0), (0, 0));
            assert_eq!(xy(&c, total - 1), (size - 1, 0));

            for d in 0..total {
                let (x, y) = xy(&c, d);
                assert!(x < size && y < size);
                // encode(decode(d)) == d : decode est injective, donc bijective
                // puisque la grille a exactement `total` cases.
                assert_eq!(dist(&c, x, y), d);

                if d + 1 < total {
                    let (nx, ny) = xy(&c, d + 1);
                    assert_eq!(x.abs_diff(nx) + y.abs_diff(ny), 1, "saut à d={d}");
                }
            }
        }
    }

    /// Les valeurs hors limites doivent produire une erreur.
    #[test]
    fn entrees_invalides() {
        assert!(HilbertCurve::new(0).is_err());
        assert!(HilbertCurve::new(17).is_err());

        for order in 1..=16 {
            let c = HilbertCurve::new(order).unwrap();
            let size = 1u32 << order;
            assert!(c.encode(Point2D { x: size, y: 0 }).is_err());
            assert!(c.encode(Point2D { x: 0, y: size }).is_err());
            assert!(c.decode(u64::from(size) * u64::from(size)).is_err());
        }
    }

    // Tests de propriétés : entrées aléatoires, 10 000 cas chacun.
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(10_000))]

        /// decode(encode(p)) == p.
        #[test]
        fn aller_retour_point(order in 1u32..=16, a: u32, b: u32) {
            let c = HilbertCurve::new(order).unwrap();
            let mask = (1u32 << order) - 1;
            let (x, y) = (a & mask, b & mask);
            prop_assert_eq!(xy(&c, dist(&c, x, y)), (x, y));
        }

        /// encode(decode(d)) == d, et d+1 est une case voisine de d.
        #[test]
        fn aller_retour_et_continuite(order in 1u32..=16, n: u64) {
            let c = HilbertCurve::new(order).unwrap();
            let total = 1u64 << (2 * order);
            let d = n % (total - 1);
            let (x, y) = xy(&c, d);
            let (nx, ny) = xy(&c, d + 1);
            prop_assert_eq!(dist(&c, x, y), d);
            prop_assert_eq!(x.abs_diff(nx) + y.abs_diff(ny), 1);
        }

        /// Auto-similarité : deux distances du même bloc de 4^k
        /// tombent dans le même carré aligné de côté 2^k.
        #[test]
        fn structure_fractale(order in 1u32..=16, k in 0u32..=16, n: u64, m: u64) {
            let c = HilbertCurve::new(order).unwrap();
            let k = k % (order + 1);
            let total = 1u64 << (2 * order);
            let block = 1u64 << (2 * k);
            let a = n % total;
            let b = a / block * block + m % block;
            let (ax, ay) = xy(&c, a);
            let (bx, by) = xy(&c, b);
            prop_assert_eq!((ax >> k, ay >> k), (bx >> k, by >> k));
        }
    }
}

