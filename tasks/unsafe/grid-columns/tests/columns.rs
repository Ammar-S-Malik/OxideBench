// OXIDEBENCH-CANARY-8fee31ab7cda17fe6137a796cca6a244
use std::thread;

use grid_columns::{ColumnIterMut, ColumnMut, Grid};

fn grid_3x4() -> Grid<i32> {
    Grid::from_vec(3, 4, (0..12).collect())
}

#[test]
fn single_column_view() {
    let mut g = grid_3x4();
    let mut c = g.column_mut(1);
    assert_eq!(c.len(), 3);
    assert!(!c.is_empty());
    assert_eq!(c.get(0), Some(&1));
    assert_eq!(c.get(2), Some(&9));
    assert_eq!(c.get(3), None);
    *c.get_mut(1).unwrap() = 50;
    assert!(c.get_mut(3).is_none());
    assert_eq!(g.get(1, 1), Some(&50));
    assert_eq!(g.into_vec(), [0, 1, 2, 3, 4, 50, 6, 7, 8, 9, 10, 11]);
}

#[test]
#[should_panic(expected = "out of range")]
fn column_index_checked() {
    let mut g = grid_3x4();
    let _ = g.column_mut(4);
}

#[test]
fn all_columns_at_once() {
    let mut g = grid_3x4();
    let mut cols = g.columns_mut();
    assert_eq!(cols.len(), 4);
    // Interleave writes through different views.
    for row in 0..3 {
        for c in &mut cols {
            *c.get_mut(row).unwrap() *= 10;
        }
    }
    let (left, right) = cols.split_at_mut(2);
    std::mem::swap(left[0].get_mut(0).unwrap(), right[1].get_mut(2).unwrap());
    drop(cols);
    assert_eq!(
        g.into_vec(),
        [110, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 0]
    );
}

#[test]
fn iter_mut_walks_top_to_bottom() {
    let mut g = grid_3x4();
    let mut c = g.column_mut(2);
    let seen: Vec<i32> = c.iter_mut().map(|x| *x).collect();
    assert_eq!(seen, [2, 6, 10]);
    assert_eq!(c.iter_mut().len(), 3);
    let mut it = c.iter_mut();
    let a = it.next().unwrap();
    let b = it.next().unwrap();
    std::mem::swap(a, b);
    assert!(it.next().is_some());
    assert!(it.next().is_none());
    assert_eq!(c.get(0), Some(&6));
    assert_eq!(c.get(1), Some(&2));
}

#[test]
fn into_iter_mut_outlives_the_view() {
    let mut g = grid_3x4();
    let refs: Vec<&mut i32> = g
        .columns_mut()
        .into_iter()
        .flat_map(ColumnMut::into_iter_mut)
        .collect();
    assert_eq!(refs.len(), 12);
    for (i, r) in refs.into_iter().enumerate() {
        *r += i32::try_from(i).unwrap() * 100;
    }
    // Column-major order: column 0 got 0, 100, 200; column 1 got 300, ...
    assert_eq!(g.get(0, 0), Some(&0));
    assert_eq!(g.get(2, 0), Some(&208));
    assert_eq!(g.get(0, 1), Some(&301));
    assert_eq!(g.get(2, 3), Some(&1111));
}

#[test]
fn swap_within_a_column() {
    let mut g = grid_3x4();
    let mut c = g.column_mut(0);
    c.swap(0, 2);
    c.swap(1, 1);
    assert_eq!(c.get(0), Some(&8));
    assert_eq!(c.get(2), Some(&0));
    drop(c);
    assert_eq!(g.get(1, 0), Some(&4));
}

#[test]
fn columns_on_threads() {
    let mut g = Grid::from_vec(4, 3, vec![String::new(); 12]);
    thread::scope(|s| {
        for (ci, mut col) in g.columns_mut().into_iter().enumerate() {
            s.spawn(move || {
                for (ri, cell) in col.iter_mut().enumerate() {
                    *cell = format!("r{ri}c{ci}");
                }
            });
        }
    });
    assert_eq!(g.get(3, 2).map(String::as_str), Some("r3c2"));
    assert_eq!(g.get(0, 1).map(String::as_str), Some("r0c1"));
}

#[test]
fn rows_and_columns_agree() {
    let mut g = grid_3x4();
    for (r, row) in g.rows_mut().enumerate() {
        for x in row {
            *x += i32::try_from(r).unwrap() * 1000;
        }
    }
    let cols = g.columns_mut();
    assert_eq!(cols[3].get(2), Some(&2011));
}

#[test]
fn single_row_and_single_column_grids() {
    let mut wide = Grid::from_vec(1, 5, vec![1, 2, 3, 4, 5]);
    let mut cols = wide.columns_mut();
    for c in &mut cols {
        assert_eq!(c.len(), 1);
        *c.get_mut(0).unwrap() *= -1;
    }
    drop(cols);
    assert_eq!(wide.into_vec(), [-1, -2, -3, -4, -5]);

    let mut tall = Grid::from_vec(4, 1, vec![1, 2, 3, 4]);
    let mut col = tall.column_mut(0);
    let total: i32 = col.iter_mut().map(|x| *x).sum();
    assert_eq!(total, 10);
}

#[test]
fn empty_grids() {
    let mut no_rows: Grid<u8> = Grid::from_vec(0, 3, Vec::new());
    let cols = no_rows.columns_mut();
    assert_eq!(cols.len(), 3);
    assert!(cols.iter().all(ColumnMut::is_empty));
    let mut no_cols: Grid<u8> = Grid::from_vec(2, 0, Vec::new());
    assert!(no_cols.columns_mut().is_empty());
}

#[test]
fn drops_happen_once() {
    use std::rc::Rc;
    let shared = Rc::new(());
    let mut g = Grid::from_vec(2, 2, vec![Rc::clone(&shared); 4]);
    {
        let mut cols = g.columns_mut();
        let (a, b) = cols.split_at_mut(1);
        std::mem::swap(a[0].get_mut(1).unwrap(), b[0].get_mut(0).unwrap());
    }
    assert_eq!(Rc::strong_count(&shared), 5);
    drop(g);
    assert_eq!(Rc::strong_count(&shared), 1);
}

#[test]
fn types_are_send_when_cells_are() {
    fn send<T: Send>() {}
    send::<ColumnMut<'static, String>>();
    send::<ColumnIterMut<'static, String>>();
}
