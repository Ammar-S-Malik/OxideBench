// OXIDEBENCH-CANARY-ca7cbf444e1308ea0715d75127146d3e
use precise_capturing::{Catalog, Item, fields};

fn item(id: u32, name: &str, price: u64, tags: &[&str]) -> Item {
    Item {
        id,
        name: name.into(),
        price_cents: price,
        tags: tags.iter().map(|t| (*t).to_string()).collect(),
    }
}

fn catalog() -> Catalog {
    Catalog::new(vec![
        item(1, "Apple", 120, &["fruit", "red"]),
        item(2, "Avocado", 250, &["fruit", "green"]),
        item(3, "Basil", 90, &["herb", "green"]),
        item(4, "apricot", 300, &["fruit"]),
    ])
}

#[test]
fn prefix_may_be_dropped_while_iterating() {
    let cat = catalog();
    let names = {
        let prefix = String::from("A");
        cat.names_with_prefix(&prefix)
    };
    assert_eq!(names.collect::<Vec<_>>(), ["Apple", "Avocado", "apricot"]);
    let mut queries: Vec<String> = vec!["b".into(), "ap".into()];
    let first = cat.names_with_prefix(&queries[0]);
    queries.clear();
    assert_eq!(first.collect::<Vec<_>>(), ["Basil"]);
}

#[test]
fn tag_list_may_be_dropped_while_iterating() {
    let cat = catalog();
    let ids = {
        let wanted = vec![String::from("fruit"), String::from("green")];
        let refs: Vec<&str> = wanted.iter().map(String::as_str).collect();
        cat.ids_tagged(&refs)
    };
    assert_eq!(ids.collect::<Vec<_>>(), [2]);
    assert_eq!(cat.ids_tagged(&[]).count(), 4);
}

#[test]
fn closures_outlive_the_catalogue() {
    let price = {
        let cat = catalog();
        cat.price_list(10)
    };
    assert_eq!(price(2), Some(225));
    assert_eq!(price(9), None);
    let mut cat = catalog();
    let full = cat.price_list(0);
    cat = Catalog::default();
    assert_eq!(full(4), Some(300));
    assert_eq!(cat.price_list(50)(1), None);
}

#[test]
fn owned_results_outlive_the_catalogue() {
    let cheap = {
        let cat = catalog();
        cat.in_price_range(100, 260)
    };
    let names: Vec<String> = cheap.map(|i| i.name).collect();
    assert_eq!(names, ["Apple", "Avocado"]);
    let mut cat = catalog();
    let all = cat.in_price_range(0, 1000);
    cat = Catalog::new(Vec::new());
    assert_eq!(all.map(|i| i.id).collect::<Vec<_>>(), [3, 1, 2, 4]);
    assert_eq!(cat.in_price_range(0, 1000).count(), 0);
}

#[test]
fn fields_borrow_only_the_line() {
    let line = String::from(" a , b,, c ");
    let parts = {
        let sep = String::from(",");
        fields(&line, &sep)
    };
    assert_eq!(parts.collect::<Vec<_>>(), ["a", "b", "", "c"]);
    let parts: Vec<&str> = {
        let sep = ";;".to_string();
        fields("x;;y", &sep).collect()
    };
    assert_eq!(parts, ["x", "y"]);
    assert_eq!(fields("", ",").collect::<Vec<_>>(), [""]);
}
