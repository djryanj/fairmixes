// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrackOrder {
    Auto,
    FileNameAsc,
    FileNameDesc,
    ReleasedAsc,
    ReleasedDesc,
    SourcePathAsc,
    SourcePathDesc,
    TitleAsc,
    TitleDesc,
    TrackNumberAsc,
    TrackNumberDesc
}

impl TrackOrder {
    pub const ALL_KEYS: [&str; 11] = [
        "auto",
        "file_name_asc",
        "file_name_desc",
        "released_asc",
        "released_desc",
        "source_path_asc",
        "source_path_desc",
        "title_asc",
        "title_desc",
        "track_number_asc",
        "track_number_desc"
    ];

    pub fn key(&self) -> &str {
        match self {
            TrackOrder::Auto => "auto",
            TrackOrder::FileNameAsc => "file_name_asc",
            TrackOrder::FileNameDesc => "file_name_desc",
            TrackOrder::ReleasedAsc => "released_asc",
            TrackOrder::ReleasedDesc => "released_desc",
            TrackOrder::SourcePathAsc => "source_path_asc",
            TrackOrder::SourcePathDesc => "source_path_desc",
            TrackOrder::TitleAsc => "title_asc",
            TrackOrder::TitleDesc => "title_desc",
            TrackOrder::TrackNumberAsc => "track_number_asc",
            TrackOrder::TrackNumberDesc => "track_number_desc"
        }
    }
}

impl Default for TrackOrder {
    fn default() -> TrackOrder {
        TrackOrder::Auto
    }
}

impl TryFrom<&str> for TrackOrder {
    type Error = ();

    fn try_from(key: &str) -> Result<TrackOrder, ()> {
        match key {
            "auto" => Ok(TrackOrder::Auto),
            "file_name_asc" => Ok(TrackOrder::FileNameAsc),
            "file_name_desc" => Ok(TrackOrder::FileNameDesc),
            "released_asc" => Ok(TrackOrder::ReleasedAsc),
            "released_desc" => Ok(TrackOrder::ReleasedDesc),
            "source_path_asc" => Ok(TrackOrder::SourcePathAsc),
            "source_path_desc" => Ok(TrackOrder::SourcePathDesc),
            "title_asc" => Ok(TrackOrder::TitleAsc),
            "title_desc" => Ok(TrackOrder::TitleDesc),
            "track_number_asc" => Ok(TrackOrder::TrackNumberAsc),
            "track_number_desc" => Ok(TrackOrder::TrackNumberDesc),
            _ => Err(())
        }
    }
}
