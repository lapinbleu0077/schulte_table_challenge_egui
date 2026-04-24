use rand::prelude::SliceRandom;
use std::collections::HashMap;

pub struct TableDimension {
    pub height: u8,
    pub width: u8,
}

#[derive(Default)]
pub enum TableType {
    TwoByTwo,
    ThreeByThree,
    #[default]
    FourByFour,
    FiveByFive,
    SixBySix,
    SevenBySeven,
    EightByEight,
    NineByNine,
    TenByTen,
}
pub struct CellProperties {
    pub cell_index: u8,
    pub value: u8,
    pub times_clicked: u32,
    pub success: bool,
}

pub struct TableProperties {
    pub table_type: TableType,
    pub last_cell_index_on_error: Option<u8>,
    pub cell_values: HashMap<u8, CellProperties>,
    pub is_ready: bool,
}

impl TableProperties {
    pub fn new() -> Self {
        Self {
            table_type: TableType::default(),
            last_cell_index_on_error: None,
            cell_values: Default::default(),
            is_ready: false,
        }
    }

    pub fn table_type(mut self, table_type: TableType) -> Self {
        self.table_type = table_type;
        self.is_ready = false;
        self
    }

    pub fn build(mut self) -> Self {
        self.last_cell_index_on_error = None;
        self.randomize_existing_cells();
        self.is_ready = true;
        self
    }

    pub fn randomize_existing_cells(&mut self) {
        self.cell_values = Self::random_existing_cell_properties(self.table_type.total_cells());
    }

    fn randomized_vec(total_cell_count: u8) -> Vec<u8> {
        let mut cells: Vec<u8> = (1..=total_cell_count).collect();
        let mut rng = rand::rng();
        cells.shuffle(&mut rng);
        cells
    }

    fn random_existing_cell_properties(total_cell_count: u8) -> HashMap<u8, CellProperties> {
        let mut cell_index = 0u8;

        Self::randomized_vec(total_cell_count)
            .into_iter()
            .map(|x| {
                cell_index += 1;
                (
                    cell_index,
                    CellProperties {
                        cell_index,
                        value: x,
                        times_clicked: 0,
                        success: false,
                    },
                )
            })
            .collect()
    }
}

impl TableType {
    pub fn table_dimension(&self) -> TableDimension {
        match self {
            TableType::TwoByTwo => TableDimension {
                height: 2,
                width: 2,
            },
            TableType::ThreeByThree => TableDimension {
                height: 3,
                width: 3,
            },
            TableType::FourByFour => TableDimension {
                height: 4,
                width: 4,
            },
            TableType::FiveByFive => TableDimension {
                height: 5,
                width: 5,
            },
            TableType::SixBySix => TableDimension {
                height: 6,
                width: 6,
            },
            TableType::SevenBySeven => TableDimension {
                height: 7,
                width: 7,
            },
            TableType::EightByEight => TableDimension {
                height: 8,
                width: 8,
            },
            TableType::NineByNine => TableDimension {
                height: 9,
                width: 9,
            },
            TableType::TenByTen => TableDimension {
                height: 10,
                width: 10,
            },
        }
    }
    pub fn total_cells(&self) -> u8 {
        let height_width = self.table_dimension();
        height_width.height * height_width.width
    }
}
