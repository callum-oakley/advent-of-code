use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    iter,
    ops::{Index, IndexMut},
};

use nalgebra::SVector;

pub type Vector = nalgebra::Vector2<i64>;
pub type Vector3 = nalgebra::Vector3<i64>;
pub type Vector4 = nalgebra::Vector4<i64>;

pub type Turn = nalgebra::Matrix2<i64>;

pub const NW: Vector = Vector::new(-1, -1);
pub const N: Vector = Vector::new(0, -1);
pub const NE: Vector = Vector::new(1, -1);
pub const W: Vector = Vector::new(-1, 0);
pub const Z: Vector = Vector::new(0, 0);
pub const E: Vector = Vector::new(1, 0);
pub const SW: Vector = Vector::new(-1, 1);
pub const S: Vector = Vector::new(0, 1);
pub const SE: Vector = Vector::new(1, 1);

pub const LEFT: Turn = Turn::new(0, 1, -1, 0);
pub const RIGHT: Turn = Turn::new(0, -1, 1, 0);

pub trait Adjacent {
    fn adjacent4(self) -> impl Iterator<Item = Vector>;
    fn adjacent5(self) -> impl Iterator<Item = Vector>;
    fn adjacent8(self) -> impl Iterator<Item = Vector>;
    fn adjacent9(self) -> impl Iterator<Item = Vector>;
}

impl Adjacent for Vector {
    fn adjacent4(self) -> impl Iterator<Item = Vector> {
        [N, W, E, S].into_iter().map(move |dir| dir + self)
    }

    fn adjacent5(self) -> impl Iterator<Item = Vector> {
        [N, W, Z, E, S].into_iter().map(move |dir| dir + self)
    }

    fn adjacent8(self) -> impl Iterator<Item = Vector> {
        [NW, N, NE, W, E, SW, S, SE]
            .into_iter()
            .map(move |dir| dir + self)
    }

    fn adjacent9(self) -> impl Iterator<Item = Vector> {
        [NW, N, NE, W, Z, E, SW, S, SE]
            .into_iter()
            .map(move |dir| dir + self)
    }
}

pub trait Adjacent3 {
    fn adjacent6(self) -> impl Iterator<Item = Vector3>;
}

impl Adjacent3 for Vector3 {
    fn adjacent6(self) -> impl Iterator<Item = Vector3> {
        (0..3).flat_map(move |axis| {
            [1, -1].into_iter().map(move |sign| {
                let mut v = self;
                v[axis] += sign;
                v
            })
        })
    }
}

pub fn reading_ord_key(v: Vector) -> [i64; 2] {
    [v.y, v.x]
}

pub fn line_segment(s: Vector, t: Vector) -> impl DoubleEndedIterator<Item = Vector> {
    let len = (t - s).abs().max();
    let dir = (t - s) / len;
    (0..=len).map(move |i| s + i * dir)
}

pub fn scan(s: &str) -> impl Iterator<Item = (Vector, char)> {
    let mut v = Z;
    s.chars().filter_map(move |c| {
        if c == '\n' {
            v.x = 0;
            v.y += 1;
            None
        } else {
            let next = (v, c);
            v.x += 1;
            Some(next)
        }
    })
}

#[derive(Debug, Clone, Copy)]
pub struct Bounds<const D: usize> {
    pub min: SVector<i64, D>,
    pub max: SVector<i64, D>,
}

impl<const D: usize> Bounds<D> {
    pub fn size(&self) -> SVector<i64, D> {
        self.max - self.min + SVector::from_element(1)
    }

    pub fn contains(&self, v: SVector<i64, D>) -> bool {
        self.min.iter().zip(&v).all(|(a, b)| a <= b) && self.max.iter().zip(&v).all(|(a, b)| a >= b)
    }
}

impl<const D: usize> FromIterator<SVector<i64, D>> for Bounds<D> {
    fn from_iter<I: IntoIterator<Item = SVector<i64, D>>>(points: I) -> Self {
        let mut points = points.into_iter();
        let point = points.next().unwrap();
        let mut res = Self {
            min: point,
            max: point,
        };

        for point in points {
            for (axis, &element) in point.iter().enumerate() {
                res.min[axis] = res.min[axis].min(element);
                res.max[axis] = res.max[axis].max(element);
            }
        }

        res
    }
}

impl<'a, const D: usize> From<&'a Vec<SVector<i64, D>>> for Bounds<D> {
    fn from(value: &'a Vec<SVector<i64, D>>) -> Self {
        value.iter().copied().collect()
    }
}

impl<'a, const D: usize> From<&'a HashSet<SVector<i64, D>>> for Bounds<D> {
    fn from(value: &'a HashSet<SVector<i64, D>>) -> Self {
        value.iter().copied().collect()
    }
}

impl<'a, const D: usize> From<&'a BTreeSet<SVector<i64, D>>> for Bounds<D> {
    fn from(value: &'a BTreeSet<SVector<i64, D>>) -> Self {
        value.iter().copied().collect()
    }
}

impl<'a, const D: usize, T> From<&'a BTreeMap<SVector<i64, D>, T>> for Bounds<D> {
    fn from(value: &'a BTreeMap<SVector<i64, D>, T>) -> Self {
        value.keys().copied().collect()
    }
}

impl<'a, const D: usize, T> From<&'a HashMap<SVector<i64, D>, T>> for Bounds<D> {
    fn from(value: &'a HashMap<SVector<i64, D>, T>) -> Self {
        value.keys().copied().collect()
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    data: Vec<T>,
    pub size: Vector,
}

impl<T> Grid<T> {
    pub fn new<V: Into<Vector>>(init: T, size: V) -> Self
    where
        T: Clone,
    {
        let size: Vector = size.into();
        let data = vec![init; usize::try_from(size.x * size.y).unwrap()];
        Self { data, size }
    }

    pub fn from_vec<V: Into<Vector>>(size: V, data: Vec<T>) -> Self {
        let size: Vector = size.into();
        assert_eq!(data.len(), usize::try_from(size.x * size.y).unwrap());
        Self { data, size }
    }

    pub fn from_iter<V: Into<Vector>, I: IntoIterator<Item = T>>(size: V, i: I) -> Self {
        Self::from_vec(size, i.into_iter().collect())
    }

    pub fn parse<F: FnMut(Vector, char) -> T>(s: &str, mut f: F) -> Self {
        let mut size = Z;
        let data: Vec<T> = scan(s)
            .map(|(v, c)| {
                size = v + SE;
                f(v, c)
            })
            .collect();
        assert!(
            size.x * size.y == i64::try_from(data.len()).unwrap(),
            "string is not rectangular",
        );
        Self::from_vec(size, data)
    }

    pub fn get<V: Into<Vector>>(&self, v: V) -> Option<&T> {
        let v: Vector = v.into();
        if 0 <= v.x && v.x < self.size.x && 0 <= v.y && v.y < self.size.y {
            Some(&self.data[usize::try_from(v.x + self.size.x * v.y).unwrap()])
        } else {
            None
        }
    }

    pub fn get_mut<V: Into<Vector>>(&mut self, v: V) -> Option<&mut T> {
        let v: Vector = v.into();
        if 0 <= v.x && v.x < self.size.x && 0 <= v.y && v.y < self.size.y {
            Some(&mut self.data[usize::try_from(v.x + self.size.x * v.y).unwrap()])
        } else {
            None
        }
    }

    pub fn contains_key<V: Into<Vector>>(&self, v: V) -> bool {
        self.get(v).is_some()
    }

    pub fn keys(&self) -> impl Iterator<Item = Vector> + use<T> {
        let size = self.size;
        let mut pos = Z;
        iter::from_fn(move || {
            if pos.y >= size.y {
                None
            } else {
                let res = pos;
                pos.x += 1;
                if pos.x >= size.x {
                    pos.x = 0;
                    pos.y += 1;
                }
                Some(res)
            }
        })
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.data.iter()
    }

    pub fn into_values(self) -> impl Iterator<Item = T> {
        self.data.into_iter()
    }

    pub fn iter(&self) -> impl Iterator<Item = (Vector, &T)> {
        self.keys().map(|k| (k, &self[k]))
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    fn flip(&self) -> Self
    where
        T: Clone,
    {
        let mut res = self.clone();
        for y in 0..self.size.y {
            for x in 0..self.size.x {
                res[[x, y]] = self[[self.size.x - 1 - x, y]].clone();
            }
        }
        res
    }

    fn rotate(&self) -> Self
    where
        T: Clone,
    {
        let mut res = self.clone();
        for y in 0..self.size.y {
            for x in 0..self.size.x {
                res[[x, y]] = self[[y, self.size.x - 1 - x]].clone();
            }
        }
        res
    }

    pub fn orientations(mut self) -> Vec<Self>
    where
        T: Clone,
    {
        let mut res = Vec::new();
        for _ in 0..2 {
            for _ in 0..3 {
                let next = self.rotate();
                res.push(self);
                self = next;
            }
            let next = self.flip();
            res.push(self);
            self = next;
        }
        res
    }
}

impl<T, V> Index<V> for Grid<T>
where
    V: Into<Vector>,
{
    type Output = T;

    fn index(&self, v: V) -> &Self::Output {
        self.get(v).unwrap()
    }
}

impl<T, V> IndexMut<V> for Grid<T>
where
    V: Into<Vector>,
{
    fn index_mut(&mut self, v: V) -> &mut Self::Output {
        self.get_mut(v).unwrap()
    }
}

impl<'a, T> IntoIterator for &'a Grid<T> {
    type Item = (Vector, &'a T);

    type IntoIter = Box<dyn Iterator<Item = Self::Item> + 'a>;

    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

impl<I> From<I> for Grid<bool>
where
    I: IntoIterator<Item = Vector> + Clone,
{
    fn from(points: I) -> Self {
        let bounds: Bounds<2> = points.clone().into_iter().collect();
        let mut res = Self::new(false, bounds.size());
        for point in points {
            res[point - bounds.min] = true;
        }
        res
    }
}

impl Grid<bool> {
    pub fn points(&self) -> impl Iterator<Item = Vector> + '_ {
        self.keys().filter(|&v| self[v])
    }
}
