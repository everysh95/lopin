use crate::{IDListLike, Store, StoreLike, TableAnyValue};


pub fn show_table(store: Store<Store<TableAnyValue>>) {
	let mut ids = store.get_ids();
	ids.sort();
	for id in ids {
		let row = store.select(id).unwrap();
		let ids = 1..(row.get_max_id() + 1);
		let row_texts: Vec<_> = ids.map(|id| {
			let v = row.select(id.clone());
			match v {
				None => "null".to_string(),
				Some(v) => {
					match v {
						TableAnyValue::IntValue(v) => v.to_string(),
						TableAnyValue::UintValue(v) => v.to_string(),
						TableAnyValue::FloatValue(v) => v.to_string(),
						TableAnyValue::StringValue(v) => format!(r#""{}""#,v),
					}
				}
			}
		}).collect();
		let row_text = format!("|{}|",row_texts.join("|"));
		println!("{}",row_text);
	}
}

pub fn show_tables(store: Store<Store<Store<TableAnyValue>>>) {
	let mut ids = store.get_ids();
	ids.sort();
	for id in ids {
		let table = store.select(id).unwrap();
		println!("table id:{}",id);
		show_table(table);
	}
}