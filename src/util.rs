use crate::{IDListLike, Store, StoreLike, TableAnyValue};


pub fn show_table(store: Store<Store<TableAnyValue>>) {
	let mut ids = store.get_ids();
	ids.sort();
	let mut texts = vec![];
	let mut max_len = vec![];
	let max_id = store.get_ids().iter().map(|id| store.select(*id).unwrap().get_max_id()).max().unwrap_or(0);
	for id in ids {
		let row = store.select(id).unwrap();
		let ids = 1..(max_id + 1);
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
		if max_len.len() == 0 {
			max_len = row_texts.iter().map(|r| r.len()).collect();
		} else {
			max_len = (0..max_len.len()).map(|r| 
				if max_len[r] < row_texts[r].len() {
					row_texts[r].len()
				} else {
					max_len[r]
				}
			).collect();
		}
		texts.push(row_texts);
	}
	let mut text_padded:Vec<Vec<String>> = vec![];
	for text_unpad in texts {
		let text_padded_r: Vec<_> = (0..text_unpad.len()).map(|i| format!("{:<width$}", text_unpad[i], width = max_len[i])).collect();
		text_padded.push(text_padded_r);
	}
	for row_texts in text_padded {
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